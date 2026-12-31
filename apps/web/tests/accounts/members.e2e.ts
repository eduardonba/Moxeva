import type { Page } from '@playwright/test';
import {
	createTenant,
	expect,
	invite,
	joinWithNewAccount,
	newEmail,
	newPerson,
	PASSWORD,
	readLink,
	signIn,
	signUp,
	test,
	usePlan
} from './helpers.js';

const title = (page: Page) => page.getByRole('heading', { level: 1 });
const menu = (page: Page) => page.getByRole('navigation').getByRole('link');
const people = (page: Page) => page.getByRole('region', { name: 'Pessoas' });
const invitations = (page: Page) => page.getByRole('region', { name: 'Convites em aberto' });
const row = (page: Page, email: string) =>
	people(page).getByRole('listitem').filter({ hasText: email });

/** Empresa de uma pessoa e outra pessoa que entrou nela por convite. */
async function team(page: Page, guest: Page, role: string) {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const email = newEmail();
	await guest.goto(await invite(page, address, email, role));
	await joinWithNewAccount(guest);
	await expect(guest).toHaveURL(address);
	await page.goto(`${address}/membros`);
	return { address, email };
}

async function changeRole(page: Page, email: string, role: string) {
	await row(page, email).getByText('Gerenciar').click();
	await row(page, email).getByLabel('Função').selectOption({ label: role });
	await row(page, email).getByRole('button', { name: 'Mudar função' }).click();
	await expect(page.getByText('Função alterada')).toBeVisible();
}

async function remove(page: Page, email: string) {
	await row(page, email).getByText('Gerenciar').click();
	await row(page, email)
		.getByRole('button', { name: /^Remover/ })
		.click();
	await page.getByRole('button', { name: 'Remover da empresa' }).click();
	await expect(row(page, email)).toHaveCount(0);
}

test('convidar quem não tem conta', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const email = newEmail();
	const link = await invite(page, address, email, 'Vendas');
	await expect(invitations(page).getByRole('listitem')).toContainText(email);
	await expect(page.getByLabel('E-mail')).toHaveValue('');

	const guest = await newPerson(browser);
	await guest.goto(link);
	await expect(title(guest)).toHaveText('Entrar em Ateliê Lume');
	await expect(guest.getByText('Ana Lima convidou você, com a função Vendas.')).toBeVisible();
	await joinWithNewAccount(guest);
	await expect(guest).toHaveURL(address);
	await expect(guest.getByText('Ateliê Lume · Vendas')).toBeVisible();
	await expect(menu(guest)).toHaveText([
		'Início',
		'Clientes',
		'Catálogo',
		'Orçamentos',
		'Propostas',
		'Plano'
	]);
	await expect(guest.getByRole('link', { name: 'Convidar pessoas' })).toHaveCount(0);

	await page.reload();
	await expect(row(page, email)).toContainText('Bia Souza');
	await expect(invitations(page)).toHaveCount(0);
	await guest.context().close();
});

test('convidar quem já tem conta: entra, volta ao convite e aceita', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const guest = await newPerson(browser);
	const email = await signUp(guest);
	const own = await createTenant(guest, 'Oficina Beta');
	const link = await invite(page, address, email, 'Leitura');

	// Um navegador em que a pessoa ainda não entrou.
	const other = await newPerson(browser);
	await other.goto(link);
	await other.getByRole('link', { name: 'Entrar para aceitar' }).click();
	await signIn(other, email, PASSWORD);
	await expect(other).toHaveURL(link);
	const secondTab = await other.context().newPage();
	await secondTab.goto(own);
	await other.getByRole('button', { name: 'Aceitar convite' }).click();
	await expect(other).toHaveURL(address);
	await expect(other.getByText('Ateliê Lume · Leitura')).toBeVisible();

	// Aceitar troca o código da sessão. A outra aba usa o mesmo cookie e continua conectada.
	await secondTab.getByRole('link', { name: 'Configurações', exact: true }).click();
	await expect(secondTab.getByLabel('Nome da empresa')).toHaveValue('Oficina Beta');
	await other.context().close();
	await guest.context().close();
});

test('convite aberto com outra conta conectada', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const email = newEmail();
	const link = await invite(page, address, email, 'Vendas');
	const guest = await newPerson(browser);
	const connected = await signUp(guest);

	await guest.goto(link);
	await expect(guest.getByText(email)).toBeVisible();
	await expect(guest.getByText(connected)).toBeVisible();
	await expect(guest.getByRole('button', { name: 'Aceitar convite' })).toHaveCount(0);
	await guest.getByRole('button', { name: 'Sair e usar o e-mail convidado' }).click();
	await expect(guest).toHaveURL(link);
	await expect(guest.getByRole('button', { name: 'Criar conta e entrar' })).toBeVisible();

	await page.reload();
	await expect(people(page).getByRole('listitem')).toHaveCount(1);
	await guest.context().close();
});

test('link reenviado, cancelado e usado', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	await usePlan(page, address, 'team');
	const [email, cancelled] = [newEmail(), newEmail()];
	const first = await invite(page, address, email, 'Vendas');
	const second = await invite(page, address, cancelled, 'Vendas');

	await page.getByRole('button', { name: `Reenviar convite para ${email}` }).click();
	await expect(page.getByText('Convite reenviado')).toBeVisible();
	const resent = await readLink(email, '/convite', first);
	await page.getByRole('button', { name: `Cancelar convite para ${cancelled}` }).click();
	await page.getByRole('button', { name: 'Cancelar convite', exact: true }).click();
	await expect(page.getByText(cancelled)).toHaveCount(0);

	const guest = await newPerson(browser);
	const seen: string[] = [];
	const refused = async (link: string) => {
		await guest.goto(link);
		await expect(title(guest)).toHaveText('Este link não funciona mais');
		seen.push(await guest.locator('main').innerText());
	};
	await refused(first);
	await refused(second);
	await guest.goto(resent);
	await joinWithNewAccount(guest);
	await expect(guest).toHaveURL(address);
	await guest.context().clearCookies();
	await refused(resent);
	expect(new Set(seen).size, 'as três recusas são iguais').toBe(1);
	await guest.context().close();
});

test('removido com a página aberta', async ({ page, browser }) => {
	const guest = await newPerson(browser);
	const { address, email } = await team(page, guest, 'Administrador');
	await remove(page, email);

	await guest.getByRole('link', { name: 'Membros', exact: true }).click();
	await expect(title(guest)).toHaveText('Página não encontrada');
	await guest.goto('/empresas');
	await expect(guest.getByText('Você ainda não participa de nenhuma empresa')).toBeVisible();
	expect((await guest.goto(address))?.status()).toBe(404);
	await guest.context().close();
});

test('função mudada com a página aberta', async ({ page, browser }) => {
	const guest = await newPerson(browser);
	const { address, email } = await team(page, guest, 'Leitura');
	await expect(menu(guest)).toHaveText([
		'Início',
		'Clientes',
		'Catálogo',
		'Orçamentos',
		'Propostas',
		'Plano'
	]);
	await changeRole(page, email, 'Administrador');
	await expect(row(page, email)).toContainText('Administrador');

	await guest.getByRole('link', { name: 'Início', exact: true }).click();
	await expect(menu(guest)).toHaveText([
		'Início',
		'Clientes',
		'Catálogo',
		'Orçamentos',
		'Propostas',
		'Membros',
		'Plano',
		'Configurações'
	]);
	await expect(guest.getByText('Ateliê Lume · Administrador')).toBeVisible();

	// Um Administrador não mexe em quem é Dono, nem oferece essa função.
	await guest.goto(`${address}/membros`);
	await expect(guest.getByText('Gerenciar')).toHaveCount(0);
	await expect(guest.getByLabel('Função').locator('option')).toHaveText([
		'Administrador',
		'Vendas',
		'Leitura'
	]);
	await guest.context().close();
});

test('o último Dono só sai depois de tornar outra pessoa Dono', async ({ page, browser }) => {
	const guest = await newPerson(browser);
	const { address, email } = await team(page, guest, 'Vendas');
	const leave = async () => {
		await page.goto('/empresas');
		await page.getByRole('button', { name: 'Sair da empresa Ateliê Lume' }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Sair da empresa' }).click();
	};
	await leave();
	await expect(page.getByRole('alert')).toHaveText(
		'Você é o único Dono. Torne outra pessoa Dono antes de sair.'
	);
	await page.goto(`${address}/membros`);
	await changeRole(page, email, 'Dono');
	await leave();
	await expect(page.getByText('Você saiu da empresa')).toBeVisible();
	await expect(page.getByText('Você ainda não participa de nenhuma empresa')).toBeVisible();
	await expect(title(page)).toBeFocused();
	expect((await page.goto(address))?.status()).toBe(404);
	await guest.context().close();
});

test('uma ação na lista não muda de página nem apaga o convite digitado', async ({
	page,
	browser
}) => {
	const guest = await newPerson(browser);
	const { address, email } = await team(page, guest, 'Leitura');
	await usePlan(page, address, 'team');
	const [open, typed] = [newEmail(), newEmail()];
	await invite(page, address, open, 'Vendas');
	await page.goto(`${address}/membros?pagina=1`);
	await changeRole(page, email, 'Vendas');
	await expect(page).toHaveURL(`${address}/membros?pagina=1`);

	await page.getByLabel('E-mail').fill(typed);
	await page.getByLabel('Função').first().selectOption({ label: 'Administrador' });
	await page.getByRole('button', { name: `Cancelar convite para ${open}` }).click();
	await page.getByRole('button', { name: 'Cancelar convite', exact: true }).click();
	await expect(invitations(page)).toHaveCount(0);
	await expect(page.getByLabel('E-mail')).toHaveValue(typed);
	await expect(page.getByLabel('Função').first()).toHaveValue('admin');
	await page.getByRole('button', { name: 'Enviar convite', exact: true }).click();
	await expect(invitations(page).getByRole('listitem')).toContainText(typed);
	await expect(page).toHaveURL(`${address}/membros?pagina=1`);
	await guest.context().close();
});

test('uma recusa no fim da lista aparece na tela', async ({ page }) => {
	await page.setViewportSize({ width: 375, height: 480 });
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	await usePlan(page, address, 'team');
	const email = newEmail();
	await invite(page, address, email, 'Vendas');
	for (let i = 0; i < 4; i++) await invite(page, address, newEmail(), 'Leitura');

	// São 3 por hora para o mesmo e-mail, e o convite já foi o primeiro.
	const resend = page.getByRole('button', { name: `Reenviar convite para ${email}` });
	for (let i = 0; i < 2; i++) {
		const done = page.waitForResponse((response) => response.url().includes('?/reenviar'));
		await resend.click();
		await done;
		await expect(resend).toBeEnabled();
	}
	await resend.scrollIntoViewIfNeeded();
	await resend.click();
	await expect(page.getByRole('alert')).toContainText('Tentativas demais');
	await expect(page.getByRole('alert')).toBeInViewport();
	await expect(resend).toBeFocused();
});

test('gerenciar só com o teclado, sem perder o foco', async ({ page, browser }) => {
	const guest = await newPerson(browser);
	const { email } = await team(page, guest, 'Leitura');
	const manage = row(page, email).getByText('Gerenciar');
	await manage.focus();
	await page.keyboard.press('Enter');
	await page.keyboard.press('Tab');
	const role = row(page, email).getByLabel('Função');
	await expect(role).toBeFocused();
	await page.keyboard.press('ArrowUp');
	await expect(role).toHaveValue('sales');
	await page.keyboard.press('Tab');
	await page.keyboard.press('Enter');
	await expect(page.getByText('Função alterada')).toBeVisible();
	await expect(row(page, email).getByRole('button', { name: 'Mudar função' })).toBeFocused();

	await page.keyboard.press('Tab');
	const removal = row(page, email).getByRole('button', { name: /^Remover/ });
	await expect(removal).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(removal).toBeFocused();
	await page.keyboard.press('Enter');
	await page.getByRole('button', { name: 'Remover da empresa' }).focus();
	await page.keyboard.press('Enter');
	await expect(row(page, email)).toHaveCount(0);
	await expect(page.getByRole('heading', { name: 'Pessoas' })).toBeFocused();
	await guest.context().close();
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('convidar, mudar função, remover, cancelar e sair', async ({ page, browser }) => {
		test.slow();
		const guest = await newPerson(browser, false);
		const { address, email } = await team(page, guest, 'Leitura');
		await usePlan(page, address, 'team');
		await changeRole(page, email, 'Administrador');
		await expect(row(page, email)).toContainText('Administrador');

		const cancelled = newEmail();
		await invite(page, address, cancelled, 'Vendas');
		// Sem JavaScript não há diálogo: o botão da lista já envia.
		await page.getByRole('button', { name: `Cancelar convite para ${cancelled}` }).click();
		await expect(page.getByRole('status')).toHaveText('Convite cancelado');
		await expect(invitations(page)).toHaveCount(0);

		await guest.goto('/empresas');
		await guest.getByRole('button', { name: 'Sair da empresa Ateliê Lume' }).click();
		await expect(guest.getByRole('status')).toHaveText('Você saiu da empresa');

		const again = await invite(page, address, email, 'Vendas');
		const elsewhere = await newPerson(browser, false);
		await elsewhere.goto(again);
		await elsewhere.getByRole('link', { name: 'Entrar para aceitar' }).click();
		await signIn(elsewhere, email, PASSWORD);
		await expect(elsewhere).toHaveURL(again);
		await elsewhere.context().close();

		await guest.goto(again);
		await guest.getByRole('button', { name: 'Aceitar convite' }).click();
		await expect(guest).toHaveURL(address);
		await page.goto(`${address}/membros`);
		await row(page, email).getByText('Gerenciar').click();
		await row(page, email)
			.getByRole('button', { name: /^Remover/ })
			.click();
		await expect(page.getByRole('status')).toHaveText('Pessoa removida');
		await expect(row(page, email)).toHaveCount(0);
		await guest.context().close();
	});
});
