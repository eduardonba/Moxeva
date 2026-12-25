import type { Page } from '@playwright/test';
import { addItem, createTenant, expect, fill, signUp, test } from './helpers.js';

const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const names = (page: Page) => page.getByRole('table').getByRole('link');

/** Uma pessoa com a própria empresa: devolve o endereço do catálogo dela. */
async function catalog(page: Page) {
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	return { address, list: `${address}/catalogo` };
}

test('a vida de um item do catálogo', async ({ page }) => {
	const { address, list } = await catalog(page);
	await addItem(page, address, { Nome: 'Armação leve', Código: 'AB-1/4', Preço: '1234,5' });
	await expect(page.getByText('Item cadastrado')).toBeVisible();
	await expect(page.getByRole('cell', { name: 'R$ 1.234,50' })).toBeVisible();
	await page.goto(`${list}/novo`);
	await page.getByLabel('Tipo').selectOption({ label: 'Serviço' });
	await fill(page, { Nome: 'Conserto', Unidade: 'hora', Preço: '0' });
	await button(page, 'Cadastrar').click();
	await expect(names(page)).toHaveText(['Armação leve', 'Conserto']);

	await page.getByLabel('Tipo').selectOption({ label: 'Serviço' });
	await expect(names(page)).toHaveText(['Conserto']);
	await page.goto(list);
	for (const [typed, found] of [
		['armacao', ['Armação leve']],
		['ab-1/4', ['Armação leve']],
		['14', []]
	] as const) {
		await page.getByRole('searchbox', { name: 'Buscar' }).fill(typed);
		await button(page, 'Buscar').click();
		await expect(page).toHaveURL(new RegExp(`busca=${encodeURIComponent(typed)}`, 'i'));
		await expect(names(page)).toHaveText([...found]);
	}

	await page.goto(list);
	await names(page).first().click();
	await page.getByLabel('Preço').fill('2.000');
	await button(page, 'Salvar').click();
	await expect(page.getByText('Item salvo')).toBeVisible();
	// A edição seguinte, sem recarregar a página, não pode parecer um conflito.
	await page.getByLabel('Preço').fill('2.500,00');
	const saved = page.waitForResponse((response) => response.request().method() === 'POST');
	await button(page, 'Salvar').click();
	await saved;
	await expect(button(page, 'Salvar')).toBeEnabled();
	await expect(page.getByRole('alert')).toHaveCount(0);
	await page.reload();
	await expect(page.getByLabel('Preço')).toHaveValue('2.500,00');

	await page.getByLabel('Descrição').fill('Em titânio');
	await button(page, 'Arquivar').click();
	await expect(button(page, 'Desarquivar')).toBeVisible();
	await expect(page.getByLabel('Descrição')).toHaveValue('Em titânio');
	await button(page, 'Desarquivar').click();
	await button(page, 'Excluir').click();
	await button(page, 'Excluir item').click();
	await expect(page).toHaveURL(`${list}?excluido=1`);
	await expect(names(page)).toHaveText(['Conserto']);
});

test('duas abas mudando o mesmo preço', async ({ page }) => {
	const { address } = await catalog(page);
	await addItem(page, address, { Nome: 'Armação', Preço: '10' });
	await names(page).click();
	await expect(page.getByLabel('Preço')).toHaveValue('10,00');
	const other = await page.context().newPage();
	await other.goto(page.url());
	await page.getByLabel('Preço').fill('12');
	await button(page, 'Salvar').click();
	await expect(page.getByText('Item salvo')).toBeVisible();

	await other.getByLabel('Preço').fill('15');
	await button(other, 'Salvar').click();
	await expect(other.getByRole('alert')).toContainText(/Preço\s*R\$\s12,00/);
	await expect(other.getByLabel('Preço')).toHaveValue('15,00');
	await button(other, 'Salvar').click();
	await expect(other.getByText('Item salvo')).toBeVisible();
	await page.reload();
	await expect(page.getByLabel('Preço')).toHaveValue('15,00');
});

test('código repetido leva ao outro item', async ({ page }) => {
	const { address, list } = await catalog(page);
	await addItem(page, address, { Nome: 'Armação', Código: 'AB-1', Preço: '10' });
	await page.goto(`${list}/novo`);
	await fill(page, { Nome: 'Outra', Código: 'ab-1', Preço: '20' });
	await button(page, 'Cadastrar').click();
	await expect(page.getByLabel('Código')).toHaveAttribute('aria-invalid', 'true');
	await expect(page.getByLabel('Preço')).toHaveValue('20,00');
	await page.getByRole('link', { name: 'Abrir o cadastro que já existe' }).click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Armação');
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('todo o caminho de um item, com o preço exato', async ({ page }) => {
		const { address, list } = await catalog(page);
		await page.goto(`${list}/novo`);
		await fill(page, { Nome: 'Armação', Preço: 'dez' });
		await button(page, 'Cadastrar').click();
		await expect(page.getByLabel('Preço')).toHaveAttribute('aria-invalid', 'true');
		await expect(page.getByLabel('Preço')).toHaveValue('dez');
		await expect(page.getByLabel('Nome')).toHaveValue('Armação');

		await addItem(page, address, { Nome: 'Armação', Preço: '1.234,56' });
		await expect(page.getByText('Item cadastrado')).toBeVisible();
		await expect(page.getByRole('cell', { name: 'R$ 1.234,56' })).toBeVisible();
		await names(page).click();
		await expect(page.getByLabel('Preço')).toHaveValue('1.234,56');
		await page.getByLabel('Preço').fill('2.000,10');
		await button(page, 'Salvar').click();
		await expect(page.getByRole('status')).toHaveText('Item salvo');
		await expect(page.getByLabel('Preço')).toHaveValue('2.000,10');
		await button(page, 'Arquivar').click();
		await expect(page.getByRole('status')).toHaveText('Item arquivado');
		await button(page, 'Excluir').click();
		await expect(page.getByRole('alert')).toContainText('Excluir Armação?');
		await button(page, 'Excluir item').click();
		await expect(page.getByText('Item excluído')).toBeVisible();
		await expect(page.getByText('O catálogo está vazio')).toBeVisible();
	});
});
