import { randomBytes, randomUUID } from 'node:crypto';
import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, test as base, type Browser, type Page } from '@playwright/test';
import { collectCspViolations } from '../e2e/helpers/csp.js';
import { MAIL_DIR } from './servers.js';

export const PASSWORD = 'uma frase bem longa';
export const NEW_PASSWORD = 'outra frase bem longa';

/** Endereço de documentação (RFC 3849) que nenhum outro cenário usa. */
export function clientIp(): string {
	const group = () => randomBytes(2).toString('hex');
	return `2001:db8:${group()}:${group()}::1`;
}

/** Violações de CSP nas páginas de `newPerson`. Os cenários de um processo rodam um por vez. */
const others: (() => string[])[] = [];

/** Todo cenário tem IP próprio e falha se alguma tela, de qualquer pessoa, violar a CSP. */
export const test = base.extend<{ csp: void }>({
	// O Playwright exige o padrão de objeto aqui, mesmo sem usar nenhuma fixture.
	// eslint-disable-next-line no-empty-pattern
	extraHTTPHeaders: async ({}, use) => use({ 'x-e2e-client-ip': clientIp() }),
	csp: [
		async ({ page }, use) => {
			others.length = 0;
			const violations = await collectCspViolations(page);
			await use();
			const all = [violations, ...others].flatMap((list) => list());
			expect(all, 'violações de CSP').toEqual([]);
		},
		{ auto: true }
	]
});

export { expect };

export function newEmail(): string {
	return `e2e-${randomUUID()}@exemplo.com`;
}

/** Outra pessoa, em outro navegador e em outro endereço de rede. */
export async function newPerson(browser: Browser, javaScriptEnabled = true): Promise<Page> {
	const context = await browser.newContext({
		javaScriptEnabled,
		extraHTTPHeaders: { 'x-e2e-client-ip': clientIp() }
	});
	const page = await context.newPage();
	others.push(await collectCspViolations(page));
	return page;
}

/**
 * Caminho do link do e-mail mais recente desse tipo para o endereço. Depois de reenviar, `previous`
 * é o link que já se conhecia: espera chegar um diferente.
 */
export async function readLink(email: string, path: string, previous = ''): Promise<string> {
	let link = '';
	await expect(async () => {
		// A API grava cada mensagem como `<data>-<tipo>-<destinatário>.html`.
		const files = (await readdir(MAIL_DIR)).filter((file) => file.endsWith(`-${email}.html`));
		for (const file of files.sort()) {
			const content = await readFile(join(MAIL_DIR, file), 'utf8');
			link = new RegExp(`${path}\\?token=[0-9a-f]{64}`).exec(content)?.[0] ?? link;
		}
		expect(link, `e-mail com ${path}`).not.toBe('');
		expect(link, 'link novo').not.toBe(previous);
	}).toPass({ timeout: 15_000 });
	return link;
}

export async function signUp(page: Page, email = newEmail()): Promise<string> {
	await page.goto('/cadastro');
	await page.getByLabel('E-mail').fill(email);
	await page.getByRole('button', { name: 'Continuar' }).click();
	await expect(page.getByRole('heading', { name: 'Confira seu e-mail' })).toBeVisible();
	await page.goto(await readLink(email, '/cadastro/confirmar'));
	await page.getByLabel('Seu nome').fill('Ana Lima');
	await page.getByLabel('Senha', { exact: true }).fill(PASSWORD);
	await page.getByRole('button', { name: 'Criar conta' }).click();
	await expect(page).toHaveURL('/empresas/nova');
	return email;
}

/** Cria uma empresa pela tela e devolve o endereço dela, como `/t/atelie-lume`. */
export async function createTenant(page: Page, name: string): Promise<string> {
	await page.goto('/empresas/nova');
	await page.getByLabel('Nome da empresa').fill(name);
	await page.getByRole('button', { name: 'Criar empresa' }).click();
	await expect(page).toHaveURL(/\/t\/[a-z0-9-]+$/);
	return new URL(page.url()).pathname;
}

/** Convida pela tela e devolve o caminho do link que chegou por e-mail. */
export async function invite(
	page: Page,
	address: string,
	email: string,
	role: string
): Promise<string> {
	await page.goto(`${address}/membros`);
	await page.getByLabel('E-mail').fill(email);
	await page.getByLabel('Função').first().selectOption({ label: role });
	await page.getByRole('button', { name: 'Enviar convite', exact: true }).click();
	await expect(page.getByText(`Convite enviado para ${email}`)).toBeVisible();
	return readLink(email, '/convite');
}

/** Cria a conta pelo convite, na página que já está aberta nele. */
export async function joinWithNewAccount(page: Page, name = 'Bia Souza'): Promise<void> {
	await page.getByLabel('Seu nome').fill(name);
	await page.getByLabel('Senha', { exact: true }).fill(PASSWORD);
	await page.getByRole('button', { name: 'Criar conta e entrar' }).click();
}

/** Preenche cada campo pelo rótulo, que pode ser o começo dele. */
export async function fill(page: Page, fields: Record<string, string>): Promise<void> {
	for (const [label, value] of Object.entries(fields)) await page.getByLabel(label).fill(value);
}

/** Cadastra um cliente pela tela e devolve o endereço da página dele. */
export async function addCustomer(
	page: Page,
	address: string,
	fields: Record<string, string>
): Promise<string> {
	await page.goto(`${address}/clientes/novo`);
	await fill(page, fields);
	await page.getByRole('button', { name: 'Cadastrar' }).click();
	await expect(page).toHaveURL(/\/clientes\/[0-9a-f-]{36}$/);
	return new URL(page.url()).pathname;
}

/** Cadastra um item do catálogo pela tela e termina na lista. */
export async function addItem(
	page: Page,
	address: string,
	fields: Record<string, string>
): Promise<void> {
	await page.goto(`${address}/catalogo/novo`);
	await fill(page, fields);
	await page.getByRole('button', { name: 'Cadastrar' }).click();
	await expect(page).toHaveURL(`${address}/catalogo?cadastrado=1`);
}

/** Começa um orçamento para um cliente que já existe e termina na página do orçamento. */
export async function addBudget(page: Page, customer: string, title: string): Promise<string> {
	const [address, id] = customer.split('/clientes/');
	await page.goto(`${address}/orcamentos/novo?cliente=${id}`);
	await page.getByLabel('Título').fill(title);
	await page.getByRole('button', { name: 'Continuar' }).click();
	await expect(page).toHaveURL(/\/orcamentos\/[0-9a-f-]{36}$/);
	return new URL(page.url()).pathname;
}

/** Item avulso como a API o recebe. */
export const looseItem = (name: string, changes: Record<string, unknown> = {}) => ({
	catalog_item_id: null,
	name,
	description: null,
	unit: 'un',
	quantity: '1',
	unit_price: '45.00',
	discount: null,
	...changes
});

/** Grava os itens pela API, com a sessão da página, para o cenário não depender do editor. */
export async function fillBudget(
	page: Page,
	budget: string,
	items: ReturnType<typeof looseItem>[],
	changes: Record<string, unknown> = {}
): Promise<void> {
	const [address, id] = budget.split('/orcamentos/');
	const url = `/api/v1${address}/budgets/${id}`;
	const { customer, title, revision } = (await (await page.request.get(url)).json()) as {
		customer: { id: string };
		title: string;
		revision: number;
	};
	const fields = { customer_id: customer.id, title, notes: null, valid_until: null };
	const response = await page.request.put(url, {
		headers: { origin: new URL(page.url()).origin },
		data: { revision, budget: { ...fields, discount: null, items, ...changes } }
	});
	expect(response.status(), await response.text()).toBe(200);
}

export async function signIn(page: Page, email: string, password: string): Promise<void> {
	await page.getByLabel('E-mail').fill(email);
	await page.getByLabel('Senha', { exact: true }).fill(password);
	await page.getByRole('button', { name: 'Entrar' }).click();
}

export async function signOut(page: Page): Promise<void> {
	await page.getByRole('button', { name: /Menu da conta/ }).click();
	await page.getByRole('menuitem', { name: 'Sair' }).click();
	await expect(page).toHaveURL('/');
}
