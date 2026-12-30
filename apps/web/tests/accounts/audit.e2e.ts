import type { Page } from '@playwright/test';
import {
	addBudget,
	addCustomer,
	callApi,
	createTenant,
	dayFromNow,
	expect,
	invite,
	joinWithNewAccount,
	newEmail,
	newPerson,
	signUp,
	test
} from './helpers.js';

const link = (page: Page, name: string) => page.getByRole('link', { name, exact: true });
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const select = (page: Page, name: string) => page.getByRole('combobox', { name });
const day = (page: Page, name: string) => page.getByLabel(name, { exact: true });

/** As frases da lista, sem o horário. */
const phrases = (page: Page) => page.locator('main ol li > p');

test('do que a equipe fez até a auditoria', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const seller = await newPerson(browser);
	const email = newEmail();
	await seller.goto(await invite(page, address, email, 'Vendas'));
	await joinWithNewAccount(seller);
	await expect(seller).toHaveURL(address);
	const customer = await addCustomer(seller, address, { Nome: 'Ótica Central' });
	const budget = await addBudget(seller, customer, 'Reforma');

	await page.goto(`${address}/configuracoes`);
	await link(page, 'Auditoria').click();
	await expect(phrases(page)).toHaveText([
		'Bia Souza criou o orçamento nº 1.',
		'Bia Souza cadastrou o cliente Ótica Central.',
		'Bia Souza aceitou o convite e entrou na função Vendas.',
		'Ana Lima convidou alguém para a função Vendas.',
		'Ana Lima criou a empresa.'
	]);
	await expect(page.locator('main')).not.toContainText(email);
	await expect(link(page, 'orçamento nº 1')).toHaveAttribute('href', budget);

	await select(page, 'Pessoa').selectOption({ label: 'Bia Souza' });
	await button(page, 'Filtrar').click();
	await expect(phrases(page)).toHaveCount(3);
	await expect(page.getByRole('status')).toHaveText('3 registros nesta página');
	await select(page, 'Assunto').selectOption({ label: 'Clientes' });
	await button(page, 'Filtrar').click();
	await expect(phrases(page)).toHaveText(['Bia Souza cadastrou o cliente Ótica Central.']);

	// Quem sai continua na lista, marcado, e o filtro escolhido continua valendo.
	const [, id] = customer.split('/clientes/');
	const { items } = await callApi<{ items: { id: string; name: string }[] }>(
		page,
		'GET',
		`${address}/members`
	);
	const member = items.find(({ name }) => name === 'Bia Souza')!;
	const removed = await page.request.delete(`/api/v1${address}/members/${member.id}`, {
		headers: { origin: new URL(page.url()).origin }
	});
	expect(removed.ok(), await removed.text()).toBe(true);
	await page.reload();
	await expect(select(page, 'Pessoa').locator('option:checked')).toHaveText('Bia Souza (saiu)');
	await expect(phrases(page)).toHaveText(['Bia Souza cadastrou o cliente Ótica Central.']);
	await link(page, 'Ótica Central').click();
	await expect(page).toHaveURL(`${address}/clientes/${id}`);
});

test('quem não pode ver não chega nela', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const seller = await newPerson(browser);
	await seller.goto(await invite(page, address, newEmail(), 'Vendas'));
	await joinWithNewAccount(seller);
	await expect(seller).toHaveURL(address);
	await seller.goto(`${address}/configuracoes`);
	await expect(link(seller, 'Auditoria')).toHaveCount(0);
	expect((await seller.goto(`${address}/configuracoes/auditoria`))?.status()).toBe(403);
	await expect(seller.getByText('Você não tem acesso a esta página')).toBeVisible();

	// O registro de uma empresa não serve de ponto da lista na outra.
	const { items } = await callApi<{ items: { id: string }[] }>(page, 'GET', `${address}/audit`);
	const other = await createTenant(page, 'Outra');
	for (const filter of ['pessoa', 'antes']) {
		await page.goto(`${other}/configuracoes/auditoria?${filter}=${items[0].id}`);
		await expect(page).toHaveURL(`${other}/configuracoes/auditoria`);
		await expect(phrases(page)).toHaveText(['Ana Lima criou a empresa.']);
	}
});

test('só com o teclado', async ({ page }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	await addCustomer(page, address, { Nome: 'Ótica Central' });
	await page.goto(`${address}/configuracoes/auditoria`);
	await select(page, 'Pessoa').focus();
	await page.keyboard.press('Tab');
	await expect(select(page, 'Assunto')).toBeFocused();
	await page.keyboard.type('Clientes');
	await page.keyboard.press('Tab');
	await expect(day(page, 'De')).toBeFocused();
	// Cada data tem três partes e o botão do calendário.
	for (let part = 0; part < 4; part++) await page.keyboard.press('Tab');
	await expect(day(page, 'Até')).toBeFocused();
	for (let part = 0; part < 4; part++) await page.keyboard.press('Tab');
	await expect(button(page, 'Filtrar')).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/assunto=customers/);
	await expect(phrases(page)).toHaveText(['Ana Lima cadastrou o cliente Ótica Central.']);
	await expect(button(page, 'Filtrar')).toBeFocused();

	// Com as datas trocadas, o leitor de tela ouve o que houve.
	await day(page, 'De').fill(dayFromNow(-1));
	await day(page, 'Até').fill(dayFromNow(-3));
	await button(page, 'Filtrar').press('Enter');
	await expect(page.getByRole('status')).toHaveText(
		'O fim precisa ser depois do começo, ou no mesmo dia.'
	);
	await day(page, 'Até').fill(dayFromNow(1));
	await button(page, 'Filtrar').press('Enter');
	await expect(page.getByRole('status')).toHaveText('1 registro nesta página');
	await page.keyboard.press('Tab');
	await expect(link(page, 'Limpar')).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(link(page, 'Ótica Central')).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/\/clientes\/[0-9a-f-]{36}$/);
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('filtrar, ir às mais antigas e voltar', async ({ page }) => {
		await signUp(page);
		const address = await createTenant(page, 'Ateliê Lume');
		const form = { kind: 'company', document: null, email: null, phone: null, notes: null };
		for (let count = 1; count <= 26; count++) {
			await callApi(page, 'POST', `${address}/customers`, {
				...form,
				name: `Cliente ${count}`,
				address: null
			});
		}
		const list = `${address}/configuracoes/auditoria`;
		await page.goto(list);
		await expect(phrases(page)).toHaveCount(25);
		await expect(phrases(page).first()).toHaveText('Ana Lima cadastrou o cliente Cliente 26.');
		await select(page, 'Assunto').selectOption({ label: 'Clientes' });
		await button(page, 'Filtrar').click();
		await expect(phrases(page)).toHaveCount(25);
		await link(page, 'Mais antigas').click();
		await expect(phrases(page)).toHaveText(['Ana Lima cadastrou o cliente Cliente 1.']);
		await expect(select(page, 'Assunto')).toHaveValue('customers');
		await expect(link(page, 'Mais antigas')).toHaveCount(0);
		await link(page, 'Voltar às mais recentes').click();
		await expect(page).toHaveURL(`${list}?assunto=customers`);
		await expect(phrases(page)).toHaveCount(25);

		await day(page, 'De').fill(dayFromNow(-1));
		await day(page, 'Até').fill(dayFromNow(-3));
		await button(page, 'Filtrar').click();
		await expect(day(page, 'Até')).toHaveAccessibleDescription(
			'O fim precisa ser depois do começo, ou no mesmo dia.'
		);
		await expect(phrases(page)).toHaveCount(0);
		await expect(day(page, 'De')).toHaveValue(dayFromNow(-1));
		await link(page, 'Limpar').click();
		await expect(page).toHaveURL(list);
		await expect(phrases(page)).toHaveCount(25);
	});
});
