import type { Browser, Page } from '@playwright/test';
import { runAdminCommand } from './database.js';
import {
	addCustomer,
	callApi,
	createTenant,
	expect,
	invite,
	joinWithNewAccount,
	newEmail,
	newPerson,
	PASSWORD,
	readyBudget,
	sendProposal,
	signIn,
	signUp,
	test
} from './helpers.js';

const link = (page: Page, name: string) => page.getByRole('link', { name, exact: true });
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name });
const notice = (page: Page) => page.getByRole('note', { name: 'Empresa suspensa' });
const missing = (page: Page) => heading(page, 'Página não encontrada');
const slugOf = (address: string) => address.split('/').at(-1)!;
const tenantPage = (address: string) => `/admin/empresas/${slugOf(address)}`;
/** As frases dos registros, sem o horário. */
const phrases = (page: Page) => page.locator('main ol li > p');

const REFUSED = 'A empresa está suspensa. Dá para ler e baixar, mas não para mudar.';

async function openAdmin(page: Page) {
	await page.getByLabel('Senha', { exact: true }).fill(PASSWORD);
	await button(page, 'Entrar').click();
}

/** Uma conta com o acesso já dado, com a administração aberta. */
async function administrator(browser: Browser, javaScript = true) {
	const page = await newPerson(browser, javaScript);
	const email = await signUp(page);
	runAdminCommand('grant', email);
	await page.goto('/admin');
	await openAdmin(page);
	await expect(heading(page, 'Empresas')).toBeVisible();
	return { page, email };
}

async function suspend(page: Page, address: string, reason = 'Uso indevido') {
	await page.goto(tenantPage(address));
	await page.getByLabel('Motivo', { exact: true }).selectOption({ label: reason });
	await page.getByLabel('Endereço da empresa').fill(slugOf(address));
	await button(page, 'Suspender empresa').click();
	await expect(page.getByText(/^Suspensa desde/)).toBeVisible();
}

test('quem não administra vê a página de um endereço que não existe', async ({ page }) => {
	/** Tudo o que a resposta diz, sem o que muda a cada pedido. */
	const answer = async (path: string, method = 'GET', accept = 'text/html') => {
		const response = await page.request.fetch(path, {
			method,
			maxRedirects: 0,
			headers: { accept, origin: new URL(page.url()).origin },
			...(method === 'POST' && { form: { password: PASSWORD, plan: 'team' } })
		});
		const headers = { ...response.headers() };
		const nonce = /'nonce-([^']+)'/.exec(headers['content-security-policy'])?.[1] ?? 'sem nonce';
		for (const name of ['date', 'etag', 'content-length', 'x-request-id']) delete headers[name];
		const clean = (text: string) =>
			text
				.replaceAll(nonce, 'NONCE')
				.replaceAll(/__sveltekit_\w+/g, 'KIT')
				.replaceAll(/(\.\.?\/)+/g, './');
		return [response.status(), clean(JSON.stringify(headers)), clean(await response.text())];
	};
	const compare = async () => {
		for (const path of [
			'/admin',
			'/admin/entrar',
			'/admin/registros',
			'/admin/empresas/atelie-lume'
		]) {
			const unknown = await answer(path.replace('admin', 'inventado'));
			expect(unknown[0]).toBe(404);
			expect(await answer(path), path).toEqual(unknown);
		}
		// O SvelteKit responde a estes por outros caminhos, alguns antes de abrir a página.
		const others = [
			['/admin/'],
			['/%61dmin'],
			['/admin/__data.json'],
			['/admin/__data.json?x-sveltekit-invalidated=1'],
			['/admin/entrar/__data.json?x-sveltekit-invalidated=001'],
			['/admin', 'POST'],
			['/admin/registros', 'PUT'],
			['/admin/entrar', 'OPTIONS'],
			['/admin/entrar?/entrar', 'POST'],
			['/admin/entrar?/entrar', 'POST', 'application/json'],
			['/admin/empresas/atelie-lume?/plano', 'POST'],
			['/api/v1/admin/tenants']
		] as const;
		for (const [path, method, accept] of others) {
			const unknown = path.replace(/admin|%61dmin/, 'inventado');
			expect(await answer(path, method, accept), `${method} ${path}`).toEqual(
				await answer(unknown, method, accept)
			);
		}
		expect((await answer('/api/v1/x/%2e%2e/admin/session'))[0]).toBe(404);
	};
	await page.goto('/');
	await compare();
	await signUp(page);
	await createTenant(page, 'Ateliê Lume');
	await compare();
	await page.goto('/admin');
	await expect(missing(page)).toBeVisible();
});

test('do comando à tela: entrar, achar pelo e-mail, trocar o plano', async ({ page, browser }) => {
	const owner = await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const boss = await newPerson(browser);
	const email = await signUp(boss);
	await boss.goto('/admin/registros');
	await expect(missing(boss)).toBeVisible();

	runAdminCommand('grant', email);
	await boss.reload();
	await expect(boss).toHaveURL('/admin/entrar?voltar=%2Fadmin%2Fregistros');
	await boss.getByLabel('Senha', { exact: true }).fill('não é esta senha');
	await button(boss, 'Entrar').click();
	await expect(boss.getByRole('alert')).toHaveText('Senha incorreta.');
	await openAdmin(boss);
	await expect(boss).toHaveURL('/admin/registros');
	await expect(phrases(boss).nth(0)).toHaveText('Ana Lima entrou na administração');
	await expect(phrases(boss).nth(1)).toHaveText('Ana Lima errou a senha da administração');
	await expect(phrases(boss).nth(2)).toHaveText(
		'Comando no servidor deu o acesso de administração a Ana Lima'
	);

	await link(boss, 'Empresas').click();
	await boss.getByLabel('Buscar').fill(owner);
	await button(boss, 'Buscar').click();
	await expect(boss.getByRole('status')).toHaveText('1 empresa');
	// Passar o mouse não abre a página dela, e por isso não fica registrado.
	await link(boss, 'Ateliê Lume').hover();
	await boss.waitForTimeout(500);
	await link(boss, 'Registros').click();
	await expect(phrases(boss).nth(0)).toHaveText('Ana Lima entrou na administração');
	await boss.goBack();
	await expect(heading(boss, 'Empresas')).toBeVisible();
	await link(boss, 'Ateliê Lume').click();
	await expect(boss).toHaveURL(tenantPage(address));
	await expect(boss.getByText(owner)).toBeVisible();

	await boss.getByLabel('Plano novo').selectOption({ label: 'Equipe' });
	await button(boss, 'Trocar plano').click();
	await expect(boss.locator('main').getByText('A empresa está no plano Equipe.')).toBeVisible();
	await expect(boss.getByLabel('Plano novo')).toHaveValue('team');
	await link(boss, 'Registros').click();
	await expect(
		phrases(boss).filter({
			hasText: `Ana Lima mudou o plano de Grátis para Equipe: Ateliê Lume (${slugOf(address)})`
		})
	).toHaveCount(1);

	await page.goto(`${address}/configuracoes/plano`);
	await expect(page.locator('main').getByText('A empresa está no plano Equipe.')).toBeVisible();
	await page.goto(`${address}/configuracoes/auditoria`);
	// Quem foi, e que a página da empresa foi aberta, ela não vê.
	await expect(page.locator('main ol li > p')).toHaveText([
		'Moxeva mudou o plano da empresa de Grátis para Equipe.',
		'Ana Lima criou a empresa.'
	]);

	await button(boss, 'Sair da administração').click();
	await expect(boss).toHaveURL('/admin/entrar');
	await expect(link(boss, 'Registros')).toHaveCount(0);
	await boss.goto('/empresas/nova');
	await expect(heading(boss, 'Criar empresa')).toBeVisible();
	await boss.context().close();
});

test('suspender e reativar, com o Dono e o cliente de páginas abertas', async ({
	page,
	browser
}) => {
	test.slow();
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const customer = await addCustomer(page, address, { Nome: 'Ótica Central' });
	const budget = await readyBudget(page, customer, 'Reforma');
	const { address: proposal, link: shared } = await sendProposal(page, budget);
	const guestEmail = newEmail();
	const invitation = await invite(page, address, guestEmail, 'Vendas');
	const client = await newPerson(browser);
	await client.goto(shared);
	await client.getByRole('link', { name: 'Aprovar', exact: true }).click();
	await client.getByLabel('Seu nome').fill('Caio Reis');
	const guest = await newPerson(browser);
	await guest.goto(invitation);
	// Uma aba que já estava aberta, com algo digitado.
	const tab = await page.context().newPage();
	await tab.goto(`${address}/clientes/novo`);
	await tab.getByLabel('Nome').fill('Padaria do Zé');
	await tab.getByLabel('Observações').fill('Prefere e-mail');

	const { page: boss } = await administrator(browser);
	await boss.goto(tenantPage(address));
	await button(boss, 'Suspender empresa').click();
	await expect(boss.getByText('Escolha o motivo.', { exact: true })).toBeVisible();
	await suspend(boss, address);
	await expect(boss.getByText('Motivo: uso indevido.')).toBeVisible();
	await expect(boss.getByLabel('Endereço da empresa')).toHaveValue('');

	await button(tab, 'Cadastrar').click();
	await expect(tab.getByRole('main').getByRole('alert')).toHaveText(REFUSED);
	await expect(tab.getByLabel('Nome')).toHaveValue('Padaria do Zé');
	await expect(tab.getByLabel('Observações')).toHaveValue('Prefere e-mail');

	await button(client, 'Confirmar aprovação').click();
	await expect(heading(client, 'Este link não vale mais')).toBeVisible();
	await expect(client.getByText(/^Sua resposta não foi registrada\./)).toBeVisible();
	await client.goto(shared);
	await expect(heading(client, 'Este link não vale mais')).toBeVisible();
	await expect(client.getByText('Peça um novo para quem enviou a proposta.')).toBeVisible();
	await expect(client.locator('body')).not.toContainText(/suspens/i);

	await joinWithNewAccount(guest);
	await expect(guest.getByRole('alert')).toHaveText(
		'Não é possível entrar nesta empresa agora. Fale com quem convidou você: este convite continua valendo até vencer.'
	);

	// O Dono lê tudo, e nenhuma tela oferece mudar.
	for (const path of [
		'',
		'/clientes',
		customer.slice(address.length),
		'/catalogo',
		'/orcamentos',
		budget.slice(address.length),
		'/propostas',
		proposal.slice(address.length),
		'/membros',
		'/configuracoes',
		'/configuracoes/plano',
		'/configuracoes/auditoria'
	]) {
		await page.goto(address + path);
		await expect(notice(page), path).toContainText('Motivo: uso indevido.');
		await expect(page.locator('main form[method="POST" i]'), path).toHaveCount(0);
		await expect(page.locator('main a[href*="/novo"], main a[href$="/editar"]'), path).toHaveCount(
			0
		);
	}
	await expect(page.locator('main ol li > p').first()).toHaveText(
		'Moxeva suspendeu a empresa (uso indevido).'
	);
	await page.goto(proposal);
	await expect(link(page, 'Baixar PDF')).toBeVisible();
	const pdf = await page.request.get(`${proposal}/pdf`);
	expect(pdf.status()).toBe(200);
	await page.goto(`${address}/clientes/novo`);
	await expect(heading(page, 'A empresa está suspensa')).toBeVisible();
	await page.goto('/empresas');
	await expect(page.getByRole('link', { name: /Ateliê Lume.*Suspensa/ })).toBeVisible();

	// A suspensão é da empresa, não da pessoa.
	const other = await createTenant(page, 'Oficina Beta');
	await expect(notice(page)).toHaveCount(0);
	await addCustomer(page, other, { Nome: 'Papelaria' });

	await suspendAgain(boss, address);
	await page.goto(address);
	await expect(notice(page)).toBeVisible();
	await expect(notice(page)).not.toContainText(/Motivo|judicial/);

	await button(boss, 'Reativar empresa').click();
	await expect(button(boss, 'Suspender empresa')).toBeVisible();
	await expect(boss.getByLabel('Motivo', { exact: true })).toHaveValue('');
	await button(tab, 'Cadastrar').click();
	await expect(tab).toHaveURL(/\/clientes\/[0-9a-f-]{36}$/);
	await client.goto(`${shared}?resposta=aprovar`);
	await client.getByLabel('Seu nome').fill('Caio Reis');
	await button(client, 'Confirmar aprovação').click();
	await expect(client.getByText(/^Proposta aprovada por/)).toBeVisible();
	await guest.getByLabel('Senha', { exact: true }).fill(PASSWORD);
	await button(guest, 'Criar conta e entrar').click();
	await expect(guest).toHaveURL(address);
	await page.goto(address);
	await expect(notice(page)).toHaveCount(0);
	await boss.goto('/admin/registros');
	for (const text of [
		'suspendeu a empresa (uso indevido)',
		'mudou o motivo da suspensão de uso indevido para pedido judicial',
		'reativou a empresa'
	]) {
		const phrase = `Ana Lima ${text}: Ateliê Lume (${slugOf(address)})`;
		await expect(phrases(boss).filter({ hasText: phrase })).toHaveCount(1);
	}
	for (const person of [boss, client, guest]) await person.context().close();
});

/** Muda o motivo para pedido judicial, na página que já está aberta. */
async function suspendAgain(page: Page, address: string) {
	await page.getByLabel('Motivo', { exact: true }).selectOption({ label: 'Pedido judicial' });
	await button(page, 'Mudar o motivo').click();
	await expect(page.getByText(`Digite ${slugOf(address)}.`, { exact: true })).toBeVisible();
	await page.getByLabel('Endereço da empresa').fill(slugOf(address));
	await button(page, 'Mudar o motivo').click();
	await expect(page.getByText('Motivo: pedido judicial.')).toBeVisible();
}

test('tirar o acesso vale no clique seguinte', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const { page: boss, email } = await administrator(browser);
	await boss.goto(tenantPage(address));
	const tab = await boss.context().newPage();
	await tab.goto('/admin');
	runAdminCommand('revoke', email);
	await boss.getByLabel('Plano novo').selectOption({ label: 'Equipe' });
	await button(boss, 'Trocar plano').click();
	await expect(missing(boss)).toBeVisible();
	await link(tab, 'Registros').click();
	await expect(missing(tab)).toBeVisible();
	const { plan } = await callApi<{ plan: { key: string } }>(page, 'GET', `${address}/subscription`);
	expect(plan.key).toBe('free');
	// A conta dela continua aberta.
	await boss.goto('/conta');
	await expect(boss.getByLabel('E-mail')).toHaveValue(email);
	await boss.context().close();
});

test('só com o teclado', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const { page: boss } = await administrator(browser);
	await boss.goto(tenantPage(address));
	await boss.getByLabel('Plano novo').focus();
	await boss.keyboard.type('Equipe');
	await boss.keyboard.press('Tab');
	await expect(button(boss, 'Trocar plano')).toBeFocused();
	await boss.keyboard.press('Enter');
	await expect(boss.locator('main').getByText('A empresa está no plano Equipe.')).toBeVisible();
	await expect(button(boss, 'Trocar plano')).toBeFocused();
	await boss.keyboard.press('Tab');
	await expect(boss.getByLabel('Motivo', { exact: true })).toBeFocused();
	await boss.keyboard.type('Segurança');
	await boss.keyboard.press('Tab');
	await boss.keyboard.type(slugOf(address));
	await boss.keyboard.press('Enter');
	await expect(boss.getByText(/^Suspensa desde/)).toBeVisible();
	// O formulário foi refeito, e o foco vai para um lugar que existe.
	await expect(heading(boss, 'Ateliê Lume')).toBeFocused();
	await button(boss, 'Reativar empresa').press('Enter');
	await expect(button(boss, 'Suspender empresa')).toBeVisible();
	await expect(heading(boss, 'Ateliê Lume')).toBeFocused();
	await boss.context().close();
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('entrar, trocar o plano, suspender, reativar e sair', async ({ page, browser }) => {
		await signUp(page);
		const address = await createTenant(page, 'Ateliê Lume');
		const { page: boss } = await administrator(browser, false);
		await boss.goto(tenantPage(address));
		await boss.getByLabel('Plano novo').selectOption({ label: 'Profissional' });
		await button(boss, 'Trocar plano').click();
		await expect(
			boss.getByRole('status').getByText('A empresa está no plano Profissional.')
		).toBeVisible();

		await boss.getByLabel('Motivo', { exact: true }).selectOption({ label: 'Segurança' });
		await boss.getByLabel('Endereço da empresa').fill('outra');
		await button(boss, 'Suspender empresa').click();
		await expect(boss.getByText(`Digite ${slugOf(address)}.`, { exact: true })).toBeVisible();
		await expect(boss.getByLabel('Motivo', { exact: true })).toHaveValue('security');
		await boss.getByLabel('Endereço da empresa').fill(slugOf(address));
		await button(boss, 'Suspender empresa').click();
		await expect(boss.getByText('Motivo: segurança.')).toBeVisible();

		await page.goto(address);
		await expect(notice(page)).toContainText('Motivo: segurança.');
		await button(boss, 'Reativar empresa').click();
		await expect(boss.getByText('Empresa reativada')).toBeVisible();
		await page.reload();
		await expect(notice(page)).toHaveCount(0);

		await button(boss, 'Sair da administração').click();
		await boss.goto('/admin');
		await expect(boss).toHaveURL('/admin/entrar?voltar=%2Fadmin');
		await boss.context().close();
	});
});

test('a sessão da administração não serve a outra conta', async ({ browser }) => {
	const { page: boss } = await administrator(browser);
	const cookies = await boss.context().cookies();
	const admin = cookies.find(({ name }) => name === '__Host-admin')!;
	expect(admin).toMatchObject({ httpOnly: true, secure: true, sameSite: 'Strict', path: '/' });
	const { page: other, email } = await administrator(browser);
	await other.goto('/entrar');
	await other.context().clearCookies();
	await other.context().addCookies([admin]);
	await other.goto('/admin');
	await expect(missing(other)).toBeVisible();
	await other.goto('/entrar');
	await signIn(other, email, PASSWORD);
	await expect(other).not.toHaveURL('/entrar');
	await other.goto('/admin');
	await expect(other).toHaveURL('/admin/entrar?voltar=%2Fadmin');
	await boss.context().close();
	await other.context().close();
});
