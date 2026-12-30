import type { Locator, Page } from '@playwright/test';
import {
	addBudget,
	addCustomer,
	clientIp,
	createTenant,
	downloadPdf,
	expect,
	fillBudget,
	looseItem,
	newPerson,
	PASSWORD,
	png,
	sendProposal,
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

const RED = png(300, 100, [200, 30, 30]);
const BLUE = png(100, 100, [30, 30, 200]);
const upload = (buffer: Buffer, name = 'logo.png', mimeType = 'image/png') => ({
	name,
	mimeType,
	buffer
});
const picker = (page: Page) => page.getByLabel('Escolher imagem');
const sendLogo = (page: Page) => page.getByRole('button', { name: 'Enviar imagem' }).click();
/** Largura e altura da imagem que apareceu de verdade na tela. */
const sizeOf = (image: Locator) =>
	image.evaluate(async (element: HTMLImageElement) => {
		await element.decode();
		return [element.naturalWidth, element.naturalHeight];
	});

test('logo: enviar, ver na proposta e com o cliente, trocar e remover', async ({
	page,
	browser
}) => {
	test.slow(); // É o caminho inteiro, dos dois lados.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const customer = await addCustomer(page, address, { Nome: 'Ótica Central' });
	const budget = await addBudget(page, customer, 'Reforma da loja');
	await fillBudget(page, budget, [looseItem('Lente')]);
	const sent = await sendProposal(page, budget);
	const client = await newPerson(browser);
	await client.goto(sent.link);
	await expect(client.getByRole('article').getByRole('img')).toHaveCount(0);

	await page.goto(`${address}/configuracoes`);
	const current = page.getByRole('img', { name: 'Logo de Ateliê Lume' });
	await expect(page.getByText('Nenhuma logo ainda.')).toBeVisible();
	// O tipo e o nome são de imagem, e o conteúdo não é.
	await picker(page).setInputFiles(upload(Buffer.from('<svg onload="alert(1)"/>')));
	await sendLogo(page);
	await expect(picker(page)).toHaveAttribute('aria-invalid', 'true');
	await expect(current).toHaveCount(0);
	await picker(page).setInputFiles(upload(png(10, 10, [0, 0, 0], 1_100_000)));
	await expect(page.getByText('A imagem passa de 1 MB. Use uma menor.')).toBeVisible();

	await picker(page).setInputFiles(upload(RED));
	await sendLogo(page);
	await expect(page.getByText('Logo atualizada')).toBeVisible();
	expect(await sizeOf(current)).toEqual([300, 100]);
	// Uma proposta já enviada também a mostra.
	await page.goto(sent.address);
	const onSheet = (person: Page) =>
		person.getByRole('article').getByRole('img', { name: 'Ateliê Lume' });
	expect(await sizeOf(onSheet(page))).toEqual([300, 100]);
	expect((await downloadPdf(page)).start).toBe('%PDF');
	await client.reload();
	expect(await sizeOf(onSheet(client))).toEqual([300, 100]);
	expect((await downloadPdf(client)).start).toBe('%PDF');

	await page.goto(`${address}/configuracoes`);
	await picker(page).setInputFiles(upload(BLUE));
	await sendLogo(page);
	await expect.poll(() => sizeOf(current)).toEqual([100, 100]);
	await client.reload();
	expect(await sizeOf(onSheet(client))).toEqual([100, 100]);

	await page.getByRole('button', { name: 'Remover', exact: true }).click();
	await expect(page.getByRole('dialog')).toContainText('inclusive das já enviadas');
	await page.getByRole('button', { name: 'Remover logo' }).click();
	await expect(page.getByText('Logo removida')).toBeVisible();
	await expect(current).toHaveCount(0);
	await client.reload();
	await expect(client.getByRole('article')).toContainText('Ateliê Lume');
	await expect(client.getByRole('article').getByRole('img')).toHaveCount(0);
	expect((await client.goto(`${sent.link}/logo`))?.status()).toBe(404);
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

	test('logo: enviar, recusar uma grande demais e remover', async ({ page }) => {
		await signUp(page);
		const address = await createTenant(page, 'Ateliê Lume');
		await page.goto(`${address}/configuracoes`);
		// Uma passa do limite da API e a outra, do limite do servidor do site.
		for (const size of [1_100_000, 2_500_000]) {
			await picker(page).setInputFiles(upload(png(10, 10, [0, 0, 0], size)));
			await sendLogo(page);
			await expect(
				page.getByText('A imagem passa de 1 MB. Use uma menor.'),
				String(size)
			).toBeVisible();
		}
		await picker(page).setInputFiles(upload(RED));
		await sendLogo(page);
		await expect(page.getByText('Logo atualizada')).toBeVisible();
		await expect(page.getByRole('img', { name: 'Logo de Ateliê Lume' })).toBeVisible();
		await page.getByRole('button', { name: 'Remover', exact: true }).click();
		await expect(page.getByRole('alert')).toContainText('Remover a logo?');
		await page.getByRole('button', { name: 'Remover logo' }).click();
		await expect(page.getByText('Nenhuma logo ainda.')).toBeVisible();
	});
});
