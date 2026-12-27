import type { Locator, Page } from '@playwright/test';
import {
	clientIp,
	createTenant,
	expect,
	PASSWORD,
	signIn,
	signOut,
	signUp,
	test
} from './helpers.js';

const switcher = (page: Page) => page.getByRole('button', { name: /^Trocar de empresa/ });
const settings = (page: Page) => page.getByRole('link', { name: 'Configurações', exact: true });
const sessionCookie = async (page: Page) =>
	(await page.context().cookies()).find(({ name }) => name === '__Host-sid')?.value;

/** As configurações têm dois formulários com "Salvar". */
const saveName = (page: Page) =>
	page
		.locator('form', { has: page.getByLabel('Nome da empresa') })
		.getByRole('button', { name: 'Salvar' })
		.click();

test('primeira empresa: criar, sair e voltar direto para ela', async ({ page }) => {
	const email = await signUp(page);
	await page.getByLabel('Nome da empresa').fill('Ateliê Lume');
	await page.getByRole('button', { name: 'Criar empresa' }).click();
	await expect(page).toHaveURL(/\/t\/atelie-lume(-[a-z0-9]{4})?$/);
	const address = new URL(page.url()).pathname;
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Olá, Ana Lima');
	await expect(page.getByText('Ateliê Lume · Dono')).toBeVisible();

	await signOut(page);
	await page.getByRole('link', { name: 'Entrar' }).click();
	await signIn(page, email, PASSWORD);
	await expect(page).toHaveURL(address);
});

test('duas abas em empresas diferentes não se misturam', async ({ page, context }) => {
	await signUp(page);
	const first = await createTenant(page, 'Empresa A');
	const second = await createTenant(page, 'Empresa B');
	const other = await context.newPage();
	await page.goto(`${first}/configuracoes`);
	await other.goto(`${second}/configuracoes`);
	const tabs = [
		[page, 'Oficina A'],
		[other, 'Oficina B']
	] as const;

	for (const [tab, name] of tabs) {
		await tab.getByLabel('Nome da empresa').fill(name);
		await saveName(tab);
		await expect(tab.getByText('Nome da empresa atualizado')).toBeVisible();
		// O nome novo chega ao seletor sem recarregar a página.
		await expect(switcher(tab)).toHaveAccessibleName(`Trocar de empresa, atual: ${name}`);
	}
	for (const [tab, name] of tabs) {
		await tab.reload();
		await expect(tab.getByLabel('Nome da empresa')).toHaveValue(name);
		await expect(switcher(tab)).toHaveAccessibleName(`Trocar de empresa, atual: ${name}`);
	}
});

test('criar empresa numa aba não desconecta a outra, que passa a mostrá-la', async ({
	page,
	context
}) => {
	await signUp(page);
	const first = await createTenant(page, 'Empresa A');
	const other = await context.newPage();
	await other.goto(first);
	const before = await sessionCookie(page);
	await createTenant(page, 'Empresa B');
	expect(await sessionCookie(page)).not.toBe(before);

	await settings(other).click();
	await expect(other).toHaveURL(`${first}/configuracoes`);
	await expect(other.getByLabel('Nome da empresa')).toHaveValue('Empresa A');
	await switcher(other).click();
	await expect(other.getByRole('menuitem', { name: 'Empresa B' })).toBeVisible();
});

test('passar o mouse em outra empresa não a abre', async ({ page }) => {
	const email = await signUp(page);
	const first = await createTenant(page, 'Empresa A');
	const second = await createTenant(page, 'Empresa B');
	const opened: string[] = [];
	page.on('request', (request) => {
		if (new URL(request.url()).pathname.startsWith(second)) opened.push(request.url());
	});
	// O SvelteKit só carrega a página quando o mouse para sobre o link (20 ms).
	const rest = async (link: Locator) => {
		await link.hover();
		await page.waitForTimeout(300);
	};

	await page.goto('/empresas');
	await rest(page.getByRole('link', { name: 'Empresa B' }));
	expect(opened).toEqual([]);
	await page.goto(first);
	await switcher(page).click();
	await rest(page.getByRole('menuitem', { name: 'Empresa B' }));
	expect(opened).toEqual([]);
	await page.keyboard.press('Escape');

	await signOut(page);
	await page.getByRole('link', { name: 'Entrar' }).click();
	await signIn(page, email, PASSWORD);
	await expect(page).toHaveURL(first);
});

test('empresa de outra pessoa parece uma que não existe', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Empresa A');
	const context = await browser.newContext({ extraHTTPHeaders: { 'x-e2e-client-ip': clientIp() } });
	const stranger = await context.newPage();
	await signUp(stranger);

	const seen: string[] = [];
	for (const path of [address, `${address}/configuracoes`, '/t/empresa-inventada']) {
		const response = await stranger.goto(path);
		expect(response?.status(), path).toBe(404);
		await expect(stranger.getByRole('heading', { level: 1 })).toHaveText('Página não encontrada');
		seen.push(await stranger.locator('body').innerText());
	}
	expect(new Set(seen).size, 'as três páginas são iguais').toBe(1);
	expect(seen[0]).not.toContain('Empresa A');
	await context.close();
});

test('trocar de empresa só com o teclado', async ({ page }) => {
	await signUp(page);
	const first = await createTenant(page, 'Empresa A');
	await createTenant(page, 'Empresa B');
	await switcher(page).focus();
	await page.keyboard.press('Enter');
	// A lista está em ordem alfabética.
	await expect(page.getByRole('menuitem', { name: 'Empresa A' })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(first);
	await expect(switcher(page)).toHaveAccessibleName('Trocar de empresa, atual: Empresa A');
	await expect(page.getByText('Empresa A · Dono')).toBeVisible();
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('criar, renomear e ir para a lista funcionam', async ({ page }) => {
		await signUp(page);
		const address = await createTenant(page, 'Ateliê Lume');
		await settings(page).click();
		await expect(page.getByLabel('Endereço no site')).toHaveValue(
			new URL(address, page.url()).pathname
		);
		const name = page.getByLabel('Nome da empresa');
		await name.fill('  ');
		await saveName(page);
		await expect(name).toHaveAttribute('aria-invalid', 'true');
		await name.fill('Ateliê Luz');
		await saveName(page);
		await expect(page.getByRole('status')).toHaveText('Nome da empresa atualizado');

		await page.getByRole('link', { name: 'Trocar de empresa' }).click();
		await expect(page).toHaveURL('/empresas');
		await page.getByRole('link', { name: 'Ateliê Luz' }).click();
		await expect(page).toHaveURL(address);
	});
});
