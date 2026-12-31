import type { Page } from '@playwright/test';
import { runTenantSql } from './database.js';
import {
	callApi,
	createTenant,
	dayFromNow,
	expect,
	fillCustomers,
	invite,
	joinWithNewAccount,
	newEmail,
	newPerson,
	readyBudget,
	sendProposal,
	signUp,
	test,
	usePlan
} from './helpers.js';

const DEMO = 'Assinatura de demonstração. Nada será cobrado.';

const planPage = (address: string) => `${address}/configuracoes/plano`;
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const plan = (page: Page, name: string) =>
	page.locator('main').getByText(`A empresa está no plano ${name}.`).first();
const refusal = (page: Page) => page.getByRole('main').getByRole('alert');
const usage = (page: Page, label: string) =>
	page.getByRole('listitem').filter({ has: page.getByRole('heading', { name: label }) });

async function shop(page: Page): Promise<string> {
	await signUp(page);
	return createTenant(page, 'Ateliê Lume');
}

/** Tenta convidar pela tela que já está aberta, sem esperar que dê certo. */
async function tryInvite(page: Page, email: string) {
	await page.getByLabel('E-mail').fill(email);
	await button(page, 'Enviar convite').click();
}

/** Um orçamento com o rascunho da proposta pronto para enviar. Devolve o endereço do rascunho. */
async function readyDraft(page: Page, customer: string, title: string): Promise<string> {
	type Draft = { id: string; title: string; revision: number };
	const budget = await readyBudget(page, customer, title);
	const [address, id] = budget.split('/orcamentos/');
	const draft = await callApi<Draft>(page, 'POST', `${address}/budgets/${id}/proposals`);
	await callApi(page, 'PUT', `${address}/proposals/${draft.id}`, {
		revision: draft.revision,
		proposal: { title: draft.title, intro: null, terms: null, valid_until: dayFromNow(30) }
	});
	return `${address}/propostas/${draft.id}`;
}

test('limite de pessoas: recusa, sobe de plano e o convite passa', async ({ page, browser }) => {
	const address = await shop(page);
	const guest = await newPerson(browser);
	await guest.goto(await invite(page, address, newEmail(), 'Vendas'));
	await joinWithNewAccount(guest);
	await expect(guest).toHaveURL(address);

	await page.goto(`${address}/membros`);
	await expect(page.getByText('A empresa está no limite de 2 pessoas')).toBeVisible();
	const email = newEmail();
	await tryInvite(page, email);
	await expect(refusal(page)).toHaveText(
		'O plano Grátis vai até 2 pessoas, contando os convites em aberto, e a empresa já tem 2. Um Dono pode mudar de plano.'
	);
	await expect(page.getByLabel('E-mail')).toHaveValue(email);

	await page.getByRole('link', { name: 'Ver plano e uso' }).click();
	await expect(page).toHaveURL(planPage(address));
	await expect(page.getByText(DEMO).first()).toBeVisible();
	await expect(usage(page, 'Pessoas')).toContainText('No limite');
	await button(page, 'Mudar para o Profissional').click();
	await expect(plan(page, 'Profissional')).toBeVisible();
	await expect(usage(page, 'Pessoas')).toContainText('2 de 5 pessoas');
	await expect(page.getByRole('heading', { level: 1 })).toBeFocused();

	await page.goto(`${address}/membros`);
	await expect(page.getByRole('note')).toHaveCount(0);
	await tryInvite(page, email);
	await expect(page.getByText(`Convite enviado para ${email}`)).toBeVisible();
	await guest.context().close();
});

test('limite de clientes: o aviso, o último, o seguinte e o arquivado', async ({ page }) => {
	const address = await shop(page);
	const customer = await fillCustomers(page, address, 49);
	await page.goto(`${address}/clientes/novo`);
	await expect(page.getByRole('note')).toContainText('Resta 1 cliente no plano Grátis.');
	await page.getByLabel('Nome').fill('Cinquenta');
	await button(page, 'Cadastrar').click();
	await expect(page).toHaveURL(/\/clientes\/[0-9a-f-]{36}$/);

	await page.goto(`${address}/clientes/novo`);
	await expect(page.getByRole('note')).toContainText('A empresa está no limite de 50 clientes');
	await page.getByLabel('Nome').fill('Cinquenta e um');
	await page.getByLabel('Observações').fill('Prefere e-mail');
	await button(page, 'Cadastrar').click();
	await expect(refusal(page)).toContainText('a empresa já tem 50. Arquive algum');
	await expect(page.getByLabel('Nome')).toHaveValue('Cinquenta e um');
	await expect(page.getByLabel('Observações')).toHaveValue('Prefere e-mail');

	// O cadastro rápido, no começo de um orçamento, esbarra no mesmo limite.
	await page.goto(`${address}/orcamentos/novo`);
	await page.getByLabel('Título').fill('Reforma');
	await page.getByRole('combobox', { name: 'Cliente' }).fill('Novato');
	await page.getByRole('option', { name: 'Cadastrar Novato' }).click();
	await button(page, 'Pessoa').click();
	await expect(refusal(page)).toContainText('a empresa já tem 50');
	await expect(page.getByLabel('Título')).toHaveValue('Reforma');

	// Arquivar abre um lugar. Ocupado por outro, o arquivado não volta.
	await page.goto(customer);
	await button(page, 'Arquivar').click();
	await expect(button(page, 'Desarquivar')).toBeVisible();
	await fillCustomers(page, address, 1);
	await page.reload();
	await expect(page.getByRole('note')).toContainText('A empresa está no limite de 50 clientes');
	await button(page, 'Desarquivar').click();
	await expect(refusal(page)).toContainText('a empresa já tem 50');
	await expect(button(page, 'Desarquivar')).toBeVisible();
});

test('limite de propostas: a versão nova não gasta', async ({ page }) => {
	const address = await shop(page);
	const customer = await fillCustomers(page, address, 1);
	const first = await readyBudget(page, customer, 'Primeiro');
	await sendProposal(page, first);
	for (let i = 2; i <= 9; i++) {
		await sendProposal(page, await readyBudget(page, customer, `Orçamento ${i}`));
	}
	const [last, extra] = [
		await readyDraft(page, customer, 'Último'),
		await readyDraft(page, customer, 'Mais um')
	];
	const send = async (draft: string) => {
		await page.goto(draft);
		await button(page, 'Gerar link').click();
		await page.getByRole('dialog').getByRole('button', { name: 'Gerar link' }).click();
	};
	await page.goto(last);
	await expect(page.getByRole('note')).toContainText('Resta 1 proposta neste mês');
	await send(last);
	await expect(page.getByText('Link gerado. Copie e mande para o cliente.')).toBeVisible();
	await send(extra);
	await expect(refusal(page)).toContainText(
		'a empresa já enviou 10. A contagem recomeça no dia 1º'
	);
	// A recusa aparece com a janela ainda se fechando, e o botão dela tem o mesmo nome.
	await expect(page.getByRole('dialog')).toBeHidden();
	await expect(button(page, 'Gerar link')).toBeVisible();
	// Outra versão de um orçamento que já foi enviado neste mês.
	await sendProposal(page, first);
	await page.goto(planPage(address));
	await expect(usage(page, 'Propostas')).toContainText('10 de 10 propostas neste mês');
});

test('descer: marcar, desistir, marcar de novo e chegar o dia', async ({ page, browser }) => {
	const address = await shop(page);
	await usePlan(page, address, 'team');
	for (const role of ['Vendas', 'Leitura']) {
		const guest = await newPerson(browser);
		await guest.goto(await invite(page, address, newEmail(), role));
		await joinWithNewAccount(guest);
		await expect(guest).toHaveURL(address);
		await guest.context().close();
	}
	await page.goto(planPage(address));
	const lower = async () => {
		await button(page, 'Mudar para o Grátis').click();
		const dialog = page.getByRole('dialog', { name: 'Mudar para o Grátis?' });
		await expect(dialog).toContainText('Ela tem 3 pessoas');
		await dialog.getByRole('button', { name: /^Mudar em 01\// }).click();
		await expect(dialog).toBeHidden();
	};
	const scheduled = page.getByRole('note').filter({ hasText: 'A empresa passa ao Grátis em 01/' });
	await lower();
	await expect(scheduled).toBeVisible();
	await expect(plan(page, 'Equipe')).toBeVisible();
	await button(page, 'Continuar no Equipe').click();
	await expect(scheduled).toHaveCount(0);
	await lower();
	await expect(scheduled).toBeVisible();

	runTenantSql(
		address,
		"UPDATE subscriptions SET next_plan_on = date_trunc('month', app_today()::timestamp)::date;"
	);
	await page.reload();
	await expect(plan(page, 'Grátis')).toBeVisible();
	await expect(scheduled).toHaveCount(0);
	await expect(usage(page, 'Pessoas')).toContainText('Acima do limite');
	await expect(usage(page, 'Pessoas')).toContainText('Nada foi apagado');
	await page.goto(`${address}/membros`);
	await expect(page.getByRole('region', { name: 'Pessoas' }).getByRole('listitem')).toHaveCount(3);
	await tryInvite(page, newEmail());
	await expect(refusal(page)).toContainText('a empresa já tem 3');
});

test('quem não é Dono vê o uso pelo menu, sem botões', async ({ page, browser }) => {
	const address = await shop(page);
	const seller = await newPerson(browser);
	await seller.goto(await invite(page, address, newEmail(), 'Vendas'));
	await joinWithNewAccount(seller);
	await expect(seller).toHaveURL(address);
	await seller.getByRole('link', { name: 'Plano', exact: true }).click();
	await expect(seller).toHaveURL(planPage(address));
	await expect(seller.getByText('Só um Dono pode mudar de plano.')).toBeVisible();
	await expect(seller.getByText(DEMO)).toBeVisible();
	await expect(usage(seller, 'Pessoas')).toContainText('2 de 2 pessoas');
	await expect(seller.getByRole('main').getByRole('button')).toHaveCount(0);
	const response = await seller.request.put(`/api/v1${address}/subscription`, {
		headers: { origin: new URL(seller.url()).origin },
		data: { plan: 'team' }
	});
	expect(response.status()).toBe(403);
	await seller.context().close();
});

test('convite sem vaga: diz o que fazer, e serve depois', async ({ page, browser }) => {
	const address = await shop(page);
	await usePlan(page, address, 'team');
	const [email, other] = [newEmail(), newEmail()];
	const [first, second] = [
		await invite(page, address, email, 'Vendas'),
		await invite(page, address, other, 'Leitura')
	];
	await usePlan(page, address, 'free');
	runTenantSql(
		address,
		"UPDATE subscriptions SET next_plan_on = date_trunc('month', app_today()::timestamp)::date;"
	);
	const [guest, late] = [await newPerson(browser), await newPerson(browser)];
	await guest.goto(first);
	await joinWithNewAccount(guest);
	await expect(guest).toHaveURL(address);
	await late.goto(second);
	await joinWithNewAccount(late, 'Caio Reis');
	await expect(late.getByRole('alert')).toHaveText(
		'A empresa está sem vagas. Fale com quem convidou você: este convite continua valendo até vencer.'
	);
	await expect(late.getByLabel('Seu nome')).toHaveValue('Caio Reis');
	await usePlan(page, address, 'professional');
	await late.getByLabel('Senha', { exact: true }).fill('uma frase bem longa');
	await button(late, 'Criar conta e entrar').click();
	await expect(late).toHaveURL(address);
	await guest.context().close();
	await late.context().close();
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('subir, descer, desistir e ser recusado', async ({ page }) => {
		const address = await shop(page);
		await invite(page, address, newEmail(), 'Vendas');
		const email = newEmail();
		await tryInvite(page, email);
		await expect(refusal(page)).toContainText('O plano Grátis vai até 2 pessoas');
		await expect(page.getByLabel('E-mail')).toHaveValue(email);

		await page.goto(planPage(address));
		await button(page, 'Mudar para o Equipe').click();
		await expect(plan(page, 'Equipe')).toBeVisible();
		for (const answer of ['Cancelar', 'confirmar']) {
			await button(page, 'Mudar para o Grátis').click();
			await expect(refusal(page)).toContainText('Mudar para o Grátis?');
			await expect(page.getByText(/^A empresa passa ao Grátis/)).toHaveCount(0);
			if (answer === 'Cancelar') {
				await page.getByRole('link', { name: 'Cancelar' }).click();
				await expect(refusal(page)).toHaveCount(0);
			} else {
				await page.getByRole('button', { name: /^Mudar em 01\// }).click();
			}
		}
		await expect(page.getByText(/^Troca marcada: a empresa passa ao Grátis em 01\//)).toBeVisible();
		await button(page, 'Continuar no Equipe').click();
		await expect(page.getByText(/^Não há troca de plano marcada\./)).toBeVisible();
		await expect(button(page, 'Continuar no Equipe')).toHaveCount(0);
	});
});
