import type { Page } from '@playwright/test';
import {
	addBudget,
	addCustomer,
	createTenant,
	expect,
	fillBudget,
	invite,
	joinWithNewAccount,
	looseItem,
	newEmail,
	newPerson,
	sendProposal,
	signUp,
	test
} from './helpers.js';

const link = (page: Page, name: string) => page.getByRole('link', { name, exact: true });

/** O que cada cartão mostra: número e, quando há, valor. */
async function cards(page: Page): Promise<Record<string, string>> {
	const shown = await page.locator('dl > div').evaluateAll((list) =>
		list.map((card) => {
			const [label, ...lines] = [...card.children].map((line) => line.textContent.trim());
			return [label, lines.slice(0, -1).join(' ').replaceAll('\u00a0', ' ')];
		})
	);
	return Object.fromEntries(shown) as Record<string, string>;
}

async function approve(client: Page, path: string) {
	await client.goto(path);
	await link(client, 'Aprovar').click();
	await client.getByLabel('Seu nome').fill('Maria Souza');
	await client.getByRole('button', { name: 'Confirmar aprovação' }).click();
	await expect(client.getByText(/^Proposta aprovada por Maria Souza/)).toBeVisible();
}

test('da empresa nova aos primeiros números', async ({ page, browser }) => {
	test.slow(); // É o caminho inteiro, dos dois lados.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	await expect(page.getByText('Cadastre um cliente')).toBeVisible();
	await expect(page.locator('dl')).toHaveCount(0);
	await expect(link(page, 'Cadastrar cliente')).toHaveAttribute('href', `${address}/clientes/novo`);

	const customer = await addCustomer(page, address, { Nome: 'Ótica Central' });
	await page.goto(address);
	await expect(page.getByRole('listitem').filter({ hasText: 'Cadastre' })).toContainText('Feito');
	await expect(link(page, 'Cadastrar cliente')).toHaveCount(0);

	const budget = await addBudget(page, customer, 'Reforma da loja');
	await fillBudget(page, budget, [looseItem('Lente', { unit_price: '1500.00' })]);
	await page.goto(address);
	expect(await cards(page)).toEqual({
		Clientes: '1',
		Orçamentos: '1 R$ 1.500,00',
		'Propostas em aberto': '0 R$ 0,00',
		'Propostas aprovadas': '0 R$ 0,00',
		'Taxa de conversão': '—'
	});
	await expect(page.getByText('Nenhuma proposta encerrada no período')).toBeVisible();
	await expect(page.getByText('Nenhuma proposta enviada ou aprovada no período.')).toBeVisible();

	const sent = await sendProposal(page, budget);
	await page.reload();
	expect(await cards(page)).toMatchObject({ 'Propostas em aberto': '1 R$ 1.500,00' });
	await approve(await newPerson(browser), sent.link);
	await page.reload();
	expect(await cards(page)).toMatchObject({
		'Propostas em aberto': '0 R$ 0,00',
		'Propostas aprovadas': '1 R$ 1.500,00',
		'Taxa de conversão': '100%'
	});
	await expect(link(page, 'Ótica Central aprovou a proposta 1')).toHaveAttribute(
		'href',
		sent.address
	);

	// O gráfico só é baixado quando chega perto da tela.
	await page.locator('#enviado-e-aprovado').scrollIntoViewIfNeeded();
	await expect(
		page.getByRole('img', { name: 'Valor enviado e aprovado por dia, em reais' })
	).toBeVisible();
	await page.getByText('Ver os números').click();
	await expect(page.getByRole('row')).toHaveCount(31);
	await expect(page.getByRole('row').last()).toContainText(/1\.500,00.*1\.500,00/s);

	await link(page, '12 meses').click();
	await expect(page).toHaveURL(`${address}?periodo=12m`);
	await expect(link(page, '12 meses')).toHaveAttribute('aria-current', 'true');
	await expect(page.getByRole('row')).toHaveCount(13);
	expect(await cards(page)).toMatchObject({ 'Propostas aprovadas': '1 R$ 1.500,00' });
	await page.goBack();
	await expect(link(page, '30 dias')).toHaveAttribute('aria-current', 'true');
	await expect(page.getByRole('row')).toHaveCount(31);
});

test('uma resposta que a equipe registrou não parece do cliente', async ({ page }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const customer = await addCustomer(page, address, { Nome: 'Ótica Central' });
	const budget = await addBudget(page, customer, 'Reforma da loja');
	await fillBudget(page, budget, [looseItem('Lente')]);
	const sent = await sendProposal(page, budget);
	await page.goto(sent.address);
	await page.getByRole('button', { name: 'Marcar como recusada' }).click();
	await page.getByRole('button', { name: 'Registrar recusa' }).last().click();
	await expect(page.getByText(/^Resposta registrada por/)).toBeVisible();
	await page.goto(address);
	await expect(link(page, 'Proposta 1 registrada como recusada pela equipe')).toBeVisible();
	await expect(page.getByText(/Ótica Central recusou/)).toHaveCount(0);
	expect(await cards(page)).toMatchObject({ 'Taxa de conversão': '0%' });
});

test('quem só lê vê o painel, sem os botões', async ({ page, browser }) => {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const reader = await newPerson(browser);
	await reader.goto(await invite(page, address, newEmail(), 'Leitura'));
	await joinWithNewAccount(reader);
	await expect(reader).toHaveURL(address);
	await expect(reader.getByText('Monte o primeiro orçamento')).toBeVisible();
	await expect(reader.locator('main').getByRole('link')).toHaveCount(0);

	const customer = await addCustomer(page, address, { Nome: 'Ótica Central' });
	await addBudget(page, customer, 'Reforma da loja');
	await reader.reload();
	expect(await cards(reader)).toMatchObject({ Orçamentos: '1 R$ 0,00' });
	await expect(link(reader, 'Novo orçamento')).toHaveCount(0);
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('números, período e tabela', async ({ page }) => {
		await signUp(page);
		const address = await createTenant(page, 'Ateliê Lume');
		const customer = await addCustomer(page, address, { Nome: 'Ótica Central' });
		const budget = await addBudget(page, customer, 'Reforma da loja');
		await fillBudget(page, budget, [looseItem('Lente')]);
		await sendProposal(page, budget);
		await page.goto(address);
		await expect(page.locator('dl > div').first()).toContainText('Clientes ativos hoje');
		await link(page, '90 dias').click();
		await expect(page).toHaveURL(`${address}?periodo=90d`);
		await page.getByText('Ver os números').click();
		await expect(page.getByRole('row').last()).toContainText(/^\s*Semana de \d\d\/\d\d/);
		await expect(page.getByRole('row').last()).toContainText('45,00');
		// O lugar do gráfico não fica com um aviso de "carregando" para sempre.
		await expect(page.locator('main').locator('.noscript\\:hidden')).toBeHidden();
	});
});
