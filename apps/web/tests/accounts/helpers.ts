import { randomBytes, randomUUID } from 'node:crypto';
import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { crc32, deflateSync } from 'node:zlib';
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

/** Chama a API com a sessão da página, e falha se ela recusar. `path` vem depois de `/v1`. */
export async function callApi<T = unknown>(
	page: Page,
	method: 'GET' | 'POST' | 'PUT',
	path: string,
	data?: unknown
): Promise<T> {
	const response = await page.request.fetch(`/api/v1${path}`, {
		method,
		headers: { origin: new URL(page.url()).origin },
		data
	});
	const text = await response.text();
	expect(response.ok(), `${method} ${path}: ${text}`).toBe(true);
	return (text ? JSON.parse(text) : undefined) as T;
}

/** Troca o plano pela API. Para baixo, só vale no dia 1º do mês seguinte. */
export const usePlan = (page: Page, address: string, plan: 'free' | 'professional' | 'team') =>
	callApi(page, 'PUT', `${address}/subscription`, { plan });

/** Cadastra pela API tantos clientes, sem passar pela tela. Devolve o último. */
export async function fillCustomers(page: Page, address: string, count: number): Promise<string> {
	let id = '';
	for (let i = 1; i <= count; i++) {
		const body = { kind: 'person', name: `Cliente ${i}`, address: null, notes: null };
		const empty = { document: null, email: null, phone: null };
		const path = `${address}/customers`;
		({ id } = await callApi<{ id: string }>(page, 'POST', path, { ...body, ...empty }));
	}
	return `${address}/clientes/${id}`;
}

/** Cria pela API um orçamento com um item, pronto para virar proposta. */
export async function readyBudget(page: Page, customer: string, title: string): Promise<string> {
	const [address, customer_id] = customer.split('/clientes/');
	const body = { customer_id, title };
	const { id } = await callApi<{ id: string }>(page, 'POST', `${address}/budgets`, body);
	await fillBudget(page, `${address}/orcamentos/${id}`, [looseItem('Lente')]);
	return `${address}/orcamentos/${id}`;
}

/** Daqui a tantos dias, como a API recebe uma data. */
export const dayFromNow = (days: number): string =>
	new Date(Date.now() + days * 86_400_000).toISOString().slice(0, 10);

/**
 * Cria e envia uma proposta pela API, com a sessão da página. Devolve o endereço dela para a empresa
 * e o que o cliente recebe, `/p/…`.
 */
export async function sendProposal(
	page: Page,
	budget: string,
	changes: Record<string, unknown> = {}
): Promise<{ address: string; link: string }> {
	type Draft = { id: string; title: string; revision: number; budget_revision: number };
	const [address, id] = budget.split('/orcamentos/');
	const draft = await callApi<Draft>(page, 'POST', `${address}/budgets/${id}/proposals`);
	const path = `${address}/proposals/${draft.id}`;
	const { revision, budget_revision } = await callApi<Draft>(page, 'PUT', path, {
		revision: draft.revision,
		proposal: {
			title: draft.title,
			intro: null,
			terms: null,
			valid_until: dayFromNow(30),
			...changes
		}
	});
	const { url } = await callApi<{ url: string }>(page, 'POST', `${path}/send`, {
		revision,
		budget_revision
	});
	return { address: `${address}/propostas/${draft.id}`, link: new URL(url).pathname };
}

/** O e-mail desse tipo para o endereço, quando chegar. */
export async function readMail(email: string, kind: string): Promise<string> {
	let content = '';
	await expect(async () => {
		const file = (await readdir(MAIL_DIR)).find((file) => file.endsWith(`-${kind}-${email}.html`));
		expect(file, `e-mail ${kind}`).toBeDefined();
		content = await readFile(join(MAIL_DIR, file!), 'utf8');
	}).toPass({ timeout: 15_000 });
	return content;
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

/** Um PNG de uma cor só. `padding` acrescenta tantos bytes, que nenhum programa mostra. */
export function png(width: number, height: number, color: [number, number, number], padding = 0) {
	const chunk = (type: string, data: Buffer) => {
		const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
		const size = Buffer.alloc(4);
		size.writeUInt32BE(data.length);
		const check = Buffer.alloc(4);
		check.writeUInt32BE(crc32(body));
		return Buffer.concat([size, body, check]);
	};
	const header = Buffer.alloc(13);
	header.writeUInt32BE(width, 0);
	header.writeUInt32BE(height, 4);
	header.set([8, 2], 8); // 8 bits por cor, RGB.
	const row = Buffer.from([0, ...Array.from({ length: width }, () => color).flat()]);
	return Buffer.concat([
		Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
		chunk('IHDR', header),
		...(padding ? [chunk('tEXt', Buffer.alloc(padding, 'x'))] : []),
		chunk('IDAT', deflateSync(Buffer.concat(Array.from({ length: height }, () => row)))),
		chunk('IEND', Buffer.alloc(0))
	]);
}

/** Aperta "Baixar PDF" e devolve o nome do arquivo e o começo dele. */
export async function downloadPdf(page: Page): Promise<{ name: string; start: string }> {
	const [download] = await Promise.all([
		page.waitForEvent('download'),
		page.getByRole('link', { name: 'Baixar PDF' }).click()
	]);
	const content = await readFile(await download.path());
	expect(content.length).toBeGreaterThan(5_000);
	return { name: download.suggestedFilename(), start: content.subarray(0, 4).toString('latin1') };
}
