import type { Browser, Page } from '@playwright/test';
import { runSql } from './database.js';
import {
	addBudget,
	addCustomer,
	createTenant,
	dayFromNow,
	downloadPdf,
	expect,
	fillBudget,
	invite,
	joinWithNewAccount,
	looseItem,
	newEmail,
	newPerson,
	readMail,
	sendProposal,
	signUp,
	test,
	usePlan
} from './helpers.js';

const title = (page: Page) => page.getByRole('heading', { level: 1 });
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const link = (page: Page, name: string) => page.getByRole('link', { name, exact: true });
const field = (page: Page, name: string) => page.getByRole('textbox', { name, exact: true });
/** A situação no alto da página. O histórico e o filtro também têm estas palavras. */
const state = (page: Page, name: string) =>
	page.locator('main').getByText(name, { exact: true }).first();
const confirm = (page: Page, name: string) => button(page, name).last().click();

/** R$ 74,03, com quantidade quebrada e os dois descontos. */
const ITEMS = [
	looseItem('Instalação', { unit: 'hora', quantity: '1.5', unit_price: '30.00' }),
	looseItem('Tinta', { unit: 'l', unit_price: '34.90' }),
	looseItem('Parafuso', { quantity: '0.333', unit_price: '0.39' })
];
const DISCOUNT = { discount: { kind: 'percent', value: '7.50' } };

/** Uma empresa com um orçamento de R$ 74,03. */
async function shop(page: Page) {
	const email = await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const customer = await addCustomer(page, address, {
		Nome: 'Ótica Central',
		CPF: '529.982.247-25'
	});
	const budget = await addBudget(page, customer, 'Reforma da loja');
	await fillBudget(page, budget, ITEMS, DISCOUNT);
	return { email, address, customer, budget };
}

/** Quem recebe o link: outro navegador, sem conta e com outro IP. */
async function open(browser: Browser, path: string, javaScriptEnabled = true): Promise<Page> {
	const client = await newPerson(browser, javaScriptEnabled);
	await client.goto(path);
	return client;
}

async function answer(client: Page, kind: 'Aprovar' | 'Recusar', note?: string) {
	await link(client, kind).click();
	await field(client, 'Seu nome').fill('Maria Souza');
	if (note) await field(client, 'Motivo (opcional)').fill(note);
	await button(client, kind === 'Aprovar' ? 'Confirmar aprovação' : 'Confirmar recusa').click();
}
const APPROVED = /^Proposta aprovada por Maria Souza em \d\d\/\d\d\/\d{4} \d\d:\d\d\.$/;
const REJECTED = /^Proposta recusada por Maria Souza em \d\d\/\d\d\/\d{4} \d\d:\d\d\.$/;

test('do orçamento ao aceite', async ({ page, browser, context }) => {
	test.slow(); // É o caminho inteiro, dos dois lados.
	await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	const { email, address, budget } = await shop(page);
	await page.goto(budget);
	await expect(page.getByText('Sem proposta', { exact: true })).toBeVisible();
	await button(page, 'Criar proposta').click();
	await expect(title(page)).toHaveText('Proposta 1');
	const proposal = new URL(page.url()).pathname;
	await field(page, 'Condições').fill('Sinal de 50%.\nO restante na entrega.');
	await page.getByLabel('Validade').fill(dayFromNow(30));
	await expect(button(page, 'Gerar link')).toBeDisabled();
	await button(page, 'Salvar').click();
	await expect(page.getByRole('article')).toContainText('O restante na entrega.');
	await expect(page.getByRole('article')).toContainText('R$ 74,03');
	await button(page, 'Gerar link').click();
	await expect(page.getByRole('dialog')).toContainText('não mudam mais');
	await confirm(page, 'Gerar link');
	await expect(page.getByText('Link gerado. Copie e mande para o cliente.')).toBeVisible();
	await button(page, 'Copiar link').click();
	await expect(button(page, 'Copiado')).toBeVisible();
	const url = await page.evaluate(() => navigator.clipboard.readText());
	expect(url).toBe(await field(page, 'Link da proposta').inputValue());
	await expect(state(page, 'Enviada')).toBeVisible();

	const client = await open(browser, url);
	await expect(title(client)).toHaveText('Reforma da loja');
	await expect(client.getByRole('article')).toContainText('R$ 74,03');
	// O documento do cliente vai mascarado: o link pode ser repassado.
	await expect(client.getByRole('article')).toContainText('***.982.247-**');
	await expect(async () => {
		await page.reload();
		await expect(state(page, 'Visualizada')).toBeVisible({ timeout: 1_000 });
	}).toPass();
	await answer(client, 'Aprovar');
	await expect(client.getByText(APPROVED)).toBeVisible();
	await expect(link(client, 'Aprovar')).toHaveCount(0);
	await client.reload();
	await expect(client.getByText(APPROVED)).toBeVisible();

	await page.reload();
	await expect(state(page, 'Aprovada')).toBeVisible();
	await expect(page.getByText(/^Aprovada pelo link por Maria Souza em/)).toBeVisible();
	await page.goto(`${address}/propostas`);
	await expect(page.getByRole('row').last()).toContainText('Aprovada');
	await page.goto(budget);
	await expect(page.getByText(/Este é o conteúdo que o cliente aprovou em/)).toBeVisible();
	await expect(button(page, 'Salvar')).toHaveCount(0);
	const mail = await readMail(email, 'proposal_answered');
	expect(mail).toContain('Sua proposta foi aprovada');
	expect(mail).toContain(`${proposal}"`);
	expect(mail).not.toContain('Maria Souza');
});

test('recusa e versão 2', async ({ page, browser }) => {
	const { budget } = await shop(page);
	const first = await sendProposal(page, budget, { terms: 'À vista', intro: 'Olá!' });
	const client = await open(browser, first.link);
	await answer(client, 'Recusar', 'Ficou caro');
	await expect(client.getByText(REJECTED)).toBeVisible();
	await expect(client.getByText('Ficou caro')).toHaveCount(0);

	await page.goto(first.address);
	await expect(page.getByText('Ficou caro')).toBeVisible();
	await button(page, 'Criar nova versão').click();
	await expect(title(page)).toHaveText('Proposta 1, versão 2');
	await expect(field(page, 'Condições')).toHaveValue('À vista');
	await expect(field(page, 'Apresentação')).toHaveValue('Olá!');
	await page.goto(first.address);
	await link(page, 'Abrir rascunho').click();
	await expect(title(page)).toHaveText('Proposta 1, versão 2');
	await client.reload();
	await expect(client.getByText(REJECTED)).toBeVisible();
});

test('a resposta foi gravada, e a conexão caiu antes de voltar', async ({ page, browser }) => {
	const { budget } = await shop(page);
	const sent = await sendProposal(page, budget);
	const client = await newPerson(browser);
	// O aviso da visita só sai depois que o JavaScript da página assumiu o formulário.
	const ready = client.waitForResponse('**/api/v1/public/proposals/viewed');
	await client.goto(sent.link);
	await ready;
	let lost = 0;
	await client.route('**/p/**', async (route) => {
		if (route.request().method() !== 'POST' || lost++) return route.fallback();
		await route.fetch({ maxRedirects: 0 });
		await route.abort('connectionreset');
	});
	await answer(client, 'Aprovar');
	await expect(client.getByRole('alert')).toContainText('ela só vale uma vez');
	await expect(field(client, 'Seu nome')).toHaveValue('Maria Souza');
	await button(client, 'Confirmar aprovação').click();
	await expect(client.getByText(APPROVED)).toBeVisible();
	await expect(client.getByRole('alert')).toHaveCount(0);
});

test('a API para no meio da resposta: nada do que foi digitado some', async ({ page, browser }) => {
	const { budget } = await shop(page);
	const sent = await sendProposal(page, budget);
	const client = await newPerson(browser);
	const ready = client.waitForResponse('**/api/v1/public/proposals/viewed');
	await client.goto(sent.link);
	await ready;
	let down = true;
	await client.route('**/p/**', (route) => {
		if (!down) return route.fallback();
		if (route.request().method() !== 'POST') return route.abort();
		const data = '[{"name":1,"note":2,"message":3},"Maria Souza","Ficou caro","x"]';
		return route.fulfill({ status: 503, json: { type: 'failure', status: 503, data } });
	});
	await answer(client, 'Recusar', 'Ficou caro');
	await expect(client.getByRole('alert')).toContainText('ela só vale uma vez');
	await expect(field(client, 'Motivo (opcional)')).toHaveValue('Ficou caro');
	down = false;
	await button(client, 'Confirmar recusa').click();
	await expect(client.getByText(REJECTED)).toBeVisible();
});

test('sai uma versão nova com o cliente lendo a antiga', async ({ page, browser }) => {
	const { budget } = await shop(page);
	const first = await sendProposal(page, budget);
	const client = await open(browser, first.link);
	await link(client, 'Aprovar').click();
	await field(client, 'Seu nome').fill('Maria Souza');
	const second = await sendProposal(page, budget);
	await button(client, 'Confirmar aprovação').click();
	await expect(title(client)).toHaveText('Este link não vale mais');
	await expect(client.getByText('Sua resposta não foi registrada.')).toBeVisible();
	await page.goto(second.address);
	await expect(state(page, 'Enviada')).toBeVisible();
	await expect(page.getByText(/pelo link por/)).toHaveCount(0);
});

test('o orçamento muda depois do envio, e vale o que foi aprovado', async ({ page, browser }) => {
	const { address, customer, budget } = await shop(page);
	const sent = await sendProposal(page, budget);
	await fillBudget(page, budget, [looseItem('Outra coisa', { unit_price: '999.00' })]);
	const client = await open(browser, sent.link);
	await answer(client, 'Aprovar');
	await expect(client.getByText(APPROVED)).toBeVisible();

	for (const path of [`${address}/orcamentos`, `${address}/propostas`, customer]) {
		await page.goto(path);
		await expect(page.getByText('R$ 74,03').first(), path).toBeVisible();
		await expect(page.getByText('R$ 999,00'), path).toHaveCount(0);
	}
	await page.goto(budget);
	await expect(page.getByRole('region', { name: 'Itens' })).toContainText('Instalação');
	await expect(page.getByText('Outra coisa')).toHaveCount(0);
	// O histórico continua contando a mudança que houve depois do envio.
	const changed = page.getByText('R$ 999,00');
	await expect(changed).toHaveCount(1);
	await expect(page.getByRole('region', { name: 'Histórico' })).toContainText('R$ 999,00');
	await button(page, 'Duplicar').click();
	await expect(title(page)).toHaveText('Orçamento 2');
	await expect(page.getByLabel('Nome do item 1')).toHaveValue('Instalação');
	await expect(page.getByText('R$ 74,03').first()).toBeVisible();
});

test('o orçamento muda com o rascunho aberto', async ({ page }) => {
	const { budget } = await shop(page);
	await page.goto(budget);
	await button(page, 'Criar proposta').click();
	// O orçamento também tem uma validade.
	await expect(title(page)).toHaveText('Proposta 1');
	await page.getByLabel('Validade').fill(dayFromNow(30));
	await button(page, 'Salvar').click();
	await expect(button(page, 'Gerar link')).toBeEnabled();
	await fillBudget(page, budget, [looseItem('Lente', { unit_price: '50.00' })]);

	await button(page, 'Gerar link').click();
	await confirm(page, 'Gerar link');
	const alert = page.getByRole('alert');
	await expect(alert).toContainText('Confira de novo antes de gerar o link.');
	// Quem usa leitor de tela é levado até o aviso, e não de volta ao botão.
	await expect(page.locator(':focus')).toContainText('Confira de novo antes de gerar o link.');
	await expect(page.getByRole('article')).toContainText('R$ 50,00');
	await button(page, 'Gerar link').click();
	await confirm(page, 'Gerar link');
	await expect(field(page, 'Link da proposta')).toBeVisible();
});

test('aprovada com o editor do orçamento aberto', async ({ page, browser }) => {
	const { budget } = await shop(page);
	const sent = await sendProposal(page, budget);
	await page.goto(budget);
	await field(page, 'Título').fill('Reforma e pintura');
	await expect(page.getByText('O cliente não muda depois do primeiro envio.')).toBeVisible();
	const client = await open(browser, sent.link);
	await answer(client, 'Aprovar');
	await expect(client.getByText(APPROVED)).toBeVisible();

	await button(page, 'Salvar').click();
	await expect(page.getByRole('alert')).toContainText('já foi aprovada');
	await expect(field(page, 'Título')).toHaveValue('Reforma e pintura');
	await button(page, 'Ver o conteúdo aprovado').click();
	await expect(page.getByText(/Este é o conteúdo que o cliente aprovou em/)).toBeVisible();
	await expect(page.getByText('Reforma e pintura')).toHaveCount(0);
	await page.reload();
	await expect(page.getByText(/Este é o conteúdo que o cliente aprovou em/)).toBeVisible();
	await expect(field(page, 'Título')).toHaveCount(0);
});

test('links que não valem dão a mesma resposta', async ({ page, browser }) => {
	test.slow(); // São quatro orçamentos.
	const { customer, budget } = await shop(page);
	const replaced = await sendProposal(page, budget);
	await page.goto(replaced.address);
	await button(page, 'Trocar link').click();
	await confirm(page, 'Trocar link');
	await expect(page.getByText('Link trocado. Mande o novo ao cliente.')).toBeVisible();
	const current = new URL(await field(page, 'Link da proposta').inputValue()).pathname;
	expect(current).not.toBe(replaced.link);

	const second = await addBudget(page, customer, 'Outro');
	await fillBudget(page, second, ITEMS);
	const canceled = await sendProposal(page, second);
	await page.goto(canceled.address);
	await button(page, 'Cancelar proposta').click();
	await confirm(page, 'Cancelar proposta');
	await expect(state(page, 'Cancelada')).toBeVisible();
	const superseded = await sendProposal(page, second);
	await sendProposal(page, second);

	const client = await open(browser, current);
	await expect(title(client)).toHaveText('Reforma da loja');
	const seen = new Set<string>();
	const paths = [replaced, canceled, superseded].map(({ link }) => link);
	for (const path of [...paths, `/p/${'x'.repeat(43)}`, '/p/%3Cscript%3E']) {
		const response = (await client.goto(path))!;
		const headers = await response.allHeaders();
		// Mudam a cada resposta, seja qual for o link.
		for (const name of ['date', 'etag', 'content-security-policy', 'content-length']) {
			delete headers[name];
		}
		const main = await client.locator('main').innerText();
		seen.add(JSON.stringify([response.status(), headers, await client.title(), main]));
	}
	expect([...seen]).toHaveLength(1);
	const [only] = seen;
	expect(only).toContain('404');
	expect(only).toContain('Este link não vale mais');
	expect(only).toContain('"cache-control":"private, no-store"');
	expect(only).toContain('"x-robots-tag":"noindex, nofollow"');
	expect(only).toContain('"referrer-policy":"strict-origin"');
});

test('vencida, só mostra a empresa, o número e a data', async ({ page, browser }) => {
	const { address, budget } = await shop(page);
	const sent = await sendProposal(page, budget, { terms: 'Sinal de 50%' });
	const client = await open(browser, sent.link);
	await link(client, 'Aprovar').click();
	await field(client, 'Seu nome').fill('Maria Souza');
	const id = sent.address.split('/').at(-1);
	const tenant = `(SELECT id FROM tenants WHERE slug = '${address.split('/').at(-1)}')`;
	// O banco não deixa mudar a validade do que foi enviado, e a tela não envia o que já venceu.
	runSql(`
		SET LOCAL row_security = on;
		ALTER TABLE tenants NO FORCE ROW LEVEL SECURITY;
		SELECT set_config('app.tenant_id', ${tenant}::text, true);
		ALTER TABLE tenants FORCE ROW LEVEL SECURITY;
		ALTER TABLE proposals DISABLE TRIGGER proposals_guard;
		UPDATE proposals SET valid_until = '2026-01-31' WHERE id = '${id}';
		ALTER TABLE proposals ENABLE TRIGGER proposals_guard;
	`);
	await button(client, 'Confirmar aprovação').click();
	await expect(client.getByText('O prazo acabou antes da sua resposta.')).toBeVisible();

	await client.goto(sent.link);
	await expect(title(client)).toHaveText('Proposta 1 de Ateliê Lume');
	await expect(client.getByText('Esta proposta venceu em 31/01/2026.')).toBeVisible();
	const source = await client.content();
	for (const secret of ['Reforma da loja', 'Ótica Central', '74.03', '74,03', 'Sinal de 50%']) {
		expect(source, secret).not.toContain(secret);
	}
	await expect(client.getByRole('link', { name: 'Baixar PDF' })).toHaveCount(0);
	for (const file of ['pdf', 'logo']) {
		const response = (await client.goto(`${sent.link}/${file}`))!;
		expect(response.status(), file).toBe(404);
		expect(response.headers()['content-type'], file).toContain('text/html');
		await expect(client.getByText(/^Este link não vale mais/), file).toBeVisible();
	}
	await page.goto(sent.address);
	await expect(state(page, 'Vencida')).toBeVisible();
	await expect(button(page, 'Criar nova versão')).toBeVisible();
});

test('PDF pela empresa e pelo cliente', async ({ page, browser }) => {
	const { budget } = await shop(page);
	await page.goto(budget);
	expect(await downloadPdf(page)).toEqual({ name: 'orcamento-1.pdf', start: '%PDF' });
	const sent = await sendProposal(page, budget);
	await page.goto(sent.address);
	expect(await downloadPdf(page)).toEqual({ name: 'proposta-1.pdf', start: '%PDF' });
	await expect(title(page)).toHaveText('Proposta 1');

	// Sem conta e sem JavaScript.
	for (const javaScript of [true, false]) {
		const client = await open(browser, sent.link, javaScript);
		expect(await downloadPdf(client)).toEqual({ name: 'proposta-1.pdf', start: '%PDF' });
	}
	// O link vale também para o arquivo, e o arquivo não abre com o link errado.
	const client = await newPerson(browser);
	const response = (await client.goto(`/p/${'x'.repeat(43)}/pdf`))!;
	expect(response.status()).toBe(404);
	await expect(client.getByText(/^Este link não vale mais/)).toBeVisible();
	await expect(client.getByRole('link', { name: 'Tentar de novo' })).toBeHidden();
	// Baixar não é responder nem fecha a proposta.
	await page.reload();
	await expect(state(page, 'Visualizada')).toBeVisible();
});

test('a prévia do WhatsApp não conta como visita', async ({ page }) => {
	const { budget } = await shop(page);
	const sent = await sendProposal(page, budget);
	const response = await page.request.get(sent.link, {
		headers: { 'user-agent': 'WhatsApp/2.23.20.0 A', cookie: '' }
	});
	expect(response.status()).toBe(200);
	const [head] = (await response.text()).split('</head>');
	expect(head).toContain('<meta property="og:title" content="Proposta de Ateliê Lume"');
	const token = sent.link.split('/').at(-1)!;
	for (const secret of ['Reforma da loja', 'Ótica Central', '74,03', 'Proposta 1', token]) {
		expect(head, secret).not.toContain(secret);
	}
	await page.goto(sent.address);
	await expect(state(page, 'Enviada')).toBeVisible();
});

test('alguém da empresa abre o link', async ({ page }) => {
	const { budget } = await shop(page);
	const sent = await sendProposal(page, budget);
	await page.goto(sent.link);
	await expect(page.getByText('Você está vendo como o cliente.')).toBeVisible();
	await expect(link(page, 'Aprovar')).toHaveCount(0);
	await page.goto(sent.address);
	await expect(state(page, 'Enviada')).toBeVisible();
});

test('o que cada função pode fazer', async ({ page, browser }) => {
	test.slow(); // Três pessoas criam conta.
	const { address, budget } = await shop(page);
	await usePlan(page, address, 'team');
	const seller = await newPerson(browser);
	await seller.goto(await invite(page, address, newEmail(), 'Vendas'));
	await joinWithNewAccount(seller);
	await expect(seller).toHaveURL(address);
	const sent = await sendProposal(seller, budget);
	await seller.goto(sent.address);
	await field(seller, 'Observação').fill('Aceitou por telefone');
	await button(seller, 'Marcar como aprovada').click();
	await expect(seller.getByRole('dialog')).toContainText('foi você, e não o cliente');
	await confirm(seller, 'Registrar aprovação');
	await expect(seller.getByText(/^Resposta registrada por Bia Souza em/)).toBeVisible();

	const reader = await newPerson(browser);
	await reader.goto(await invite(page, address, newEmail(), 'Leitura'));
	await joinWithNewAccount(reader);
	await expect(reader).toHaveURL(address);
	await reader.goto(sent.address);
	await expect(reader.getByRole('article')).toContainText('R$ 74,03');
	await expect(reader.getByText('Aceitou por telefone')).toBeVisible();
	await expect(reader.locator('main').getByRole('button')).toHaveCount(0);
	expect(await reader.content()).not.toContain(sent.link.split('/').at(-1));
	const refused = await reader.request.get(
		`/api/v1${sent.address.replace('/propostas/', '/proposals/')}/link`
	);
	expect(refused.status()).toBe(403);

	// Quem registrou foi a empresa, e é isso que o cliente lê.
	const client = await open(browser, sent.link);
	await expect(
		client.getByText(/^Ateliê Lume registrou esta proposta como aprovada em/)
	).toBeVisible();
	await expect(client.getByText('Aceitou por telefone')).toHaveCount(0);
});

test('uma proposta não abre pelo endereço de outra empresa', async ({ page }) => {
	const { address, budget } = await shop(page);
	const sent = await sendProposal(page, budget);
	const other = await createTenant(page, 'Oficina Beta');
	expect((await page.goto(sent.address.replace(address, other)))?.status()).toBe(404);
	await expect(title(page)).toHaveText('Página não encontrada');
	await page.goto(`${other}/propostas`);
	await expect(page.getByText('Nenhuma proposta ainda')).toBeVisible();
});

test('o link não vaza por nenhum pedido do navegador', async ({ page, browser }) => {
	const { budget } = await shop(page);
	const sent = await sendProposal(page, budget);
	const token = sent.link.split('/').at(-1)!;
	const client = await newPerson(browser);
	const leaks: string[] = [];
	let requests = 0;
	client.on('request', (request) => {
		requests++;
		const { pathname } = new URL(request.url());
		const own = pathname === sent.link || pathname === `${sent.link}/__data.json`;
		if (request.url().includes(token) && !own) leaks.push(request.url());
		if (request.headers().referer?.includes(token)) leaks.push(`Referer de ${request.url()}`);
	});
	const viewed = client.waitForResponse('**/api/v1/public/proposals/viewed');
	await client.goto(sent.link);
	expect((await viewed).status()).toBe(204);
	await answer(client, 'Aprovar');
	await expect(client.getByText(APPROVED)).toBeVisible();
	await client.goto('/');
	expect(requests).toBeGreaterThan(5);
	expect(leaks).toEqual([]);
});

const overflow = (page: Page, selector: string) =>
	page.locator(selector).evaluate((box) => box.scrollWidth - box.clientWidth);

test('os dois lados num celular', async ({ page, browser }) => {
	await page.setViewportSize({ width: 375, height: 667 });
	const { address, budget } = await shop(page);
	await page.goto(budget);
	await button(page, 'Criar proposta').click();
	// O orçamento também tem uma validade.
	await expect(title(page)).toHaveText('Proposta 1');
	await page.getByLabel('Validade').fill(dayFromNow(30));
	await button(page, 'Salvar').click();
	expect(await overflow(page, 'main')).toBe(0);
	await button(page, 'Gerar link').click();
	await confirm(page, 'Gerar link');
	const path = new URL(await field(page, 'Link da proposta').inputValue()).pathname;
	expect(await overflow(page, 'main')).toBe(0);
	await page.goto(`${address}/propostas`);
	await expect(page.getByRole('cell', { name: 'R$ 74,03' })).toBeVisible();
	expect(await overflow(page, 'main')).toBe(0);

	const client = await newPerson(browser);
	await client.setViewportSize({ width: 375, height: 667 });
	await client.goto(path);
	await expect(link(client, 'Aprovar')).toBeInViewport({ ratio: 1 });
	expect(await overflow(client, 'html')).toBe(0);
	await link(client, 'Aprovar').click();
	await expect(field(client, 'Seu nome')).toBeFocused();
	// O formulário vem depois do documento, e a tela precisa ir até ele.
	await expect(client.getByRole('heading', { name: 'Aprovar a proposta 1' })).toBeInViewport();
	await expect(button(client, 'Confirmar aprovação')).toBeInViewport({ ratio: 1 });
	// O teclado do celular toma cerca de metade da tela.
	await client.setViewportSize({ width: 375, height: 340 });
	// O aparelho rola até o campo quando o teclado abre. Aqui, quem rola é o foco.
	await field(client, 'Seu nome').evaluate((input) => {
		input.blur();
		input.focus();
	});
	await field(client, 'Seu nome').fill('Maria Souza');
	await expect(field(client, 'Seu nome')).toBeInViewport({ ratio: 1 });
	await expect(button(client, 'Confirmar aprovação')).toBeInViewport({ ratio: 1 });
	expect(await overflow(client, 'html')).toBe(0);
	await button(client, 'Confirmar aprovação').click();
	await expect(client.getByText(APPROVED)).toBeVisible();
});

test('os dois lados só com o teclado', async ({ page, browser }) => {
	const { budget } = await shop(page);
	/** Avança com Tab até o elemento, sem passar de cem. */
	const tabTo = async (person: Page, target: ReturnType<typeof link>) => {
		for (let step = 0; step < 100; step++) {
			if (await target.evaluate((element) => element === document.activeElement)) return;
			await person.keyboard.press('Tab');
		}
		await expect(target).toBeFocused();
	};
	await page.goto(budget);
	await tabTo(page, button(page, 'Criar proposta'));
	await page.keyboard.press('Enter');
	await expect(title(page)).toHaveText('Proposta 1');
	await page.getByLabel('Validade').fill(dayFromNow(30));
	await tabTo(page, button(page, 'Salvar'));
	await page.keyboard.press('Enter');
	await expect(button(page, 'Gerar link')).toBeEnabled();
	await tabTo(page, button(page, 'Gerar link'));
	await page.keyboard.press('Enter');
	const dialog = page.getByRole('dialog');
	await expect(dialog).toBeVisible();
	await tabTo(page, dialog.getByRole('button', { name: 'Gerar link' }));
	await page.keyboard.press('Enter');
	await expect(field(page, 'Link da proposta')).toBeVisible();
	await expect(page.locator(':focus')).toHaveCount(1);
	const path = new URL(await field(page, 'Link da proposta').inputValue()).pathname;

	const client = await open(browser, path);
	await tabTo(client, link(client, 'Recusar'));
	await client.keyboard.press('Enter');
	await expect(field(client, 'Seu nome')).toBeFocused();
	await client.keyboard.type('Maria Souza');
	await client.keyboard.press('Tab');
	await client.keyboard.type('Ficou caro');
	await client.keyboard.press('Tab');
	await expect(button(client, 'Confirmar recusa')).toBeFocused();
	await client.keyboard.press('Enter');
	await expect(client.getByText(REJECTED)).toBeFocused();
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('criar, salvar, enviar e aprovar', async ({ page, browser }) => {
		test.slow(); // É o caminho inteiro, dos dois lados.
		const { address, budget } = await shop(page);
		await page.goto(budget);
		await button(page, 'Criar proposta').click();
		await expect(title(page)).toHaveText('Proposta 1');
		await field(page, 'Condições').fill('À vista');
		await page.getByLabel('Validade').fill(dayFromNow(30));
		await button(page, 'Salvar').click();
		await expect(page.getByText('Rascunho salvo')).toBeVisible();
		await button(page, 'Gerar link').click();
		await expect(page.getByRole('alert')).toContainText('Gerar o link da proposta?');
		await button(page, 'Gerar link').first().click();
		await expect(page.getByText('Link gerado. Copie e mande para o cliente.')).toBeVisible();
		const path = new URL(await field(page, 'Link da proposta').inputValue()).pathname;

		const client = await open(browser, path, false);
		await link(client, 'Aprovar').click();
		await button(client, 'Confirmar aprovação').click();
		await expect(client.getByText('Informe seu nome.')).toBeVisible();
		await field(client, 'Seu nome').fill('Maria Souza');
		await button(client, 'Confirmar aprovação').click();
		await expect(client.getByText(APPROVED)).toBeVisible();
		expect(new URL(client.url()).pathname + new URL(client.url()).search).toBe(path);

		await page.goto(`${address}/propostas?situacao=approved`);
		await page.getByRole('table').getByRole('link').click();
		// Sem JavaScript a visita não conta, e a resposta conta.
		await expect(page.getByText(/^Aprovada pelo link por Maria Souza em/)).toBeVisible();
	});

	test('o orçamento muda depois da conferência', async ({ page }) => {
		const { budget } = await shop(page);
		await page.goto(budget);
		await button(page, 'Criar proposta').click();
		await expect(title(page)).toHaveText('Proposta 1');
		await page.getByLabel('Validade').fill(dayFromNow(30));
		await button(page, 'Salvar').click();
		await expect(page.getByRole('article')).toContainText('R$ 74,03');
		await fillBudget(page, budget, [looseItem('Lente', { unit_price: '50.00' })]);
		await button(page, 'Gerar link').click();
		await button(page, 'Gerar link').first().click();
		await expect(page.getByRole('alert')).toContainText('Confira de novo antes de gerar o link.');
		await expect(page.getByRole('article')).toContainText('R$ 50,00');
		await expect(field(page, 'Link da proposta')).toHaveCount(0);
	});

	test('recusar', async ({ page, browser }) => {
		const { budget } = await shop(page);
		const sent = await sendProposal(page, budget);
		const client = await open(browser, sent.link, false);
		await answer(client, 'Recusar', 'Ficou caro');
		await expect(client.getByText(REJECTED)).toBeVisible();
	});
});
