import type { Page } from '@playwright/test';
import {
	addBudget,
	addCustomer,
	addItem,
	createTenant,
	downloadPdf,
	expect,
	fill,
	fillBudget,
	invite,
	joinWithNewAccount,
	looseItem,
	newEmail,
	newPerson,
	PASSWORD,
	signIn,
	signOut,
	signUp,
	test,
	usePlan
} from './helpers.js';

const title = (page: Page) => page.getByRole('heading', { level: 1 });
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const names = (page: Page) => page.getByRole('table').getByRole('link');
const row = (page: Page, position: number) =>
	page.getByRole('group', { name: new RegExp(`^Item ${position}:`) });
const summary = (page: Page) => page.getByRole('region', { name: 'Total e salvar' });
const budgetTitle = (page: Page) => page.getByRole('textbox', { name: 'Título', exact: true });

/** Uma pessoa com a própria empresa e um cliente. */
async function shop(page: Page) {
	const email = await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const customer = await addCustomer(page, address, { Nome: 'Ótica Central' });
	return { email, address, customer };
}

async function save(page: Page) {
	await button(page, 'Salvar').click();
	await expect(page.getByText('Tudo salvo.')).toBeVisible();
}

/** Aceita a pergunta do navegador ao sair com mudanças. */
const acceptLeaving = (page: Page) => page.on('dialog', (dialog) => void dialog.accept());

test('a vida de um orçamento', async ({ page }) => {
	test.slow(); // É o caminho inteiro.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const list = `${address}/orcamentos`;
	await addItem(page, address, { Nome: 'Tinta', Unidade: 'l', Preço: '19,90' });

	await page.goto(address);
	await page.getByRole('link', { name: 'Novo orçamento' }).click();
	await page.getByRole('combobox', { name: 'Cliente' }).fill('Ótica Central');
	await page.getByRole('option', { name: 'Cadastrar Ótica Central' }).click();
	await button(page, 'Empresa').click();
	await expect(page.getByLabel('Título')).toBeFocused();
	await page.getByLabel('Título').fill('Reforma da loja');
	await button(page, 'Continuar').click();
	await expect(title(page)).toHaveText('Orçamento 1');
	const budget = new URL(page.url()).pathname;

	await page.getByRole('combobox', { name: 'Adicionar do catálogo' }).fill('tinta');
	await page.getByRole('option', { name: /Tinta/ }).click();
	await expect(row(page, 1).getByLabel('Preço')).toHaveValue('19,90');
	await row(page, 1).getByLabel('Quantidade').fill('2');
	await row(page, 1)
		.getByLabel(/em percentual ou em reais/)
		.selectOption('R$');
	await row(page, 1).getByRole('textbox', { name: 'Desconto' }).fill('4,90');
	for (const [position, name, quantity, price] of [
		[2, 'Lente', '1,5', '33,33'],
		[3, 'Frete', '0,5', '0,25']
	] as const) {
		await button(page, 'Adicionar item avulso').click();
		await page.getByLabel(`Nome do item ${position}`).fill(name);
		await row(page, position).getByLabel('Quantidade').fill(quantity);
		await row(page, position).getByLabel('Preço').fill(price);
	}
	await row(page, 2).getByRole('textbox', { name: 'Desconto' }).fill('10');
	await summary(page).getByRole('textbox', { name: 'Desconto geral' }).fill('7,5');
	for (const [position, total] of [
		[1, 'R$ 34,90'],
		[2, 'R$ 45,00'],
		[3, 'R$ 0,13']
	] as const) {
		await expect(row(page, position)).toContainText(`Total do item ${total}`);
	}
	const totals = summary(page).locator('dd');
	await expect(totals).toHaveText(['R$ 80,03', 'R$ 6,00', 'R$ 74,03']);
	await button(page, 'Descer Tinta').click();
	await expect(button(page, 'Descer Tinta')).toBeFocused();
	await save(page);

	await page.reload();
	await expect(totals).toHaveText(['R$ 80,03', 'R$ 6,00', 'R$ 74,03']);
	await expect(page.getByLabel('Nome do item 1')).toHaveValue('Lente');
	await expect(row(page, 1).getByLabel('Quantidade')).toHaveValue('1,5');
	await expect(page.getByLabel('Nome do item 2')).toHaveValue('Tinta');
	await expect(page.getByRole('region', { name: 'Histórico' })).toContainText(
		'Ana Lima mudou itens e desconto. Total de R$ 0,00 para R$ 74,03.'
	);

	await button(page, 'Duplicar').click();
	await expect(title(page)).toHaveText('Orçamento 2');
	await expect(totals).toHaveText(['R$ 80,03', 'R$ 6,00', 'R$ 74,03']);
	await expect(page.getByText('criou o orçamento a partir do nº 1.')).toBeVisible();

	await page.goto(list);
	await expect(page.getByRole('cell', { name: 'R$ 74,03' })).toHaveCount(2);
	await page.getByRole('searchbox', { name: 'Buscar' }).fill('1');
	await button(page, 'Buscar').click();
	await expect(names(page)).toHaveCount(1);
	await names(page).click();
	await expect(page).toHaveURL(budget);
	await button(page, 'Arquivar').click();
	await expect(button(page, 'Desarquivar')).toBeVisible();
	await page.goto(list);
	await expect(names(page)).toHaveCount(1);
	await page.goto(budget);
	await button(page, 'Desarquivar').click();
	await expect(button(page, 'Arquivar')).toBeVisible();

	await page.goto(`${address}/clientes`);
	await names(page).click();
	await expect(page.getByRole('cell', { name: 'R$ 74,03' })).toHaveCount(2);
	await page.goto(budget);
	await button(page, 'Excluir').click();
	await button(page, 'Excluir orçamento').click();
	await expect(page).toHaveURL(`${list}?excluido=1`);
	await expect(page.getByText('Orçamento excluído')).toBeVisible();
	expect((await page.goto(budget))?.status()).toBe(404);
});

test('o catálogo muda, e o orçamento continua igual', async ({ page }) => {
	const { address, customer } = await shop(page);
	await addItem(page, address, { Nome: 'Tinta', Preço: '19,90' });
	const item = await names(page).getAttribute('href');
	const budget = await addBudget(page, customer, 'Pintura');
	await page.getByRole('combobox', { name: 'Adicionar do catálogo' }).click();
	await page.getByRole('option', { name: /Tinta/ }).click();
	await save(page);

	await page.goto(item!);
	await expect(button(page, 'Excluir')).toHaveCount(0);
	await expect(page.getByText('Já está em um orçamento')).toBeVisible();
	await fill(page, { Nome: 'Tinta cara', Preço: '99' });
	await button(page, 'Salvar').click();
	await expect(page.getByText('Item salvo')).toBeVisible();
	await page.goto(budget);
	await expect(page.getByLabel('Nome do item 1')).toHaveValue('Tinta');
	await expect(summary(page).locator('dd').last()).toHaveText('R$ 19,90');
});

test('recarregar no meio não perde o que foi digitado', async ({ page }) => {
	const { customer } = await shop(page);
	await addBudget(page, customer, 'Óculos');
	acceptLeaving(page);
	await budgetTitle(page).fill('Óculos novos');
	await button(page, 'Adicionar item avulso').click();
	await page.getByLabel('Nome do item 1').fill('Lente');
	await page.reload();
	await expect(page.getByText('Recuperamos o que você não tinha salvado.')).toBeVisible();
	await expect(budgetTitle(page)).toHaveValue('Óculos novos');
	await expect(page.getByLabel('Nome do item 1')).toHaveValue('Lente');
	await button(page, 'Descartar').click();
	await expect(budgetTitle(page)).toHaveValue('Óculos');
	await expect(page.getByLabel('Nome do item 1')).toHaveCount(0);
	await page.reload();
	await expect(budgetTitle(page)).toHaveValue('Óculos');
	await expect(page.getByText('Recuperamos')).toHaveCount(0);
});

test('o PDF traz o que está salvo, e baixar não perde o que não está', async ({ page }) => {
	const { customer } = await shop(page);
	const budget = await addBudget(page, customer, 'Reforma da loja');
	await fillBudget(page, budget, [looseItem('Lente')]);
	await page.goto(budget);
	await budgetTitle(page).fill('Reforma e pintura');
	await expect(page.getByText('O PDF traz a última versão salva.')).toBeVisible();
	// Abre em outra aba: nesta, o navegador perguntaria se a pessoa quer sair sem salvar.
	const asked: string[] = [];
	page.on('dialog', (dialog) => {
		asked.push(dialog.type());
		void dialog.accept();
	});
	// O Playwright atribui o arquivo a esta, porque a outra fecha antes de existir.
	expect((await downloadPdf(page)).name).toBe('orcamento-1.pdf');
	await expect(budgetTitle(page)).toHaveValue('Reforma e pintura');
	expect(asked).toEqual([]);
	await save(page);
	await expect(page.getByText('O PDF traz a última versão salva.')).toHaveCount(0);
	expect((await downloadPdf(page)).name).toBe('orcamento-1.pdf');
});

test('a sessão termina no meio: entrar de novo traz tudo de volta', async ({ page, browser }) => {
	const { email, customer } = await shop(page);
	const budget = await addBudget(page, customer, 'Óculos');
	await expect(button(page, 'Salvar')).toBeVisible();
	const other = await newPerson(browser);
	await other.goto('/entrar');
	await signIn(other, email, PASSWORD);
	await expect(other).not.toHaveURL(/entrar/);
	await other.goto('/conta/seguranca');
	await button(other, 'Desconectar os outros').click();
	await other.getByRole('dialog').getByRole('button', { name: 'Desconectar' }).click();
	await expect(button(other, 'Desconectar os outros')).toHaveCount(0);
	await other.context().close();

	await budgetTitle(page).fill('Óculos novos');
	await button(page, 'Salvar').click();
	await expect(page.getByRole('alert')).toContainText('Sua sessão terminou');
	await page.getByRole('link', { name: 'Entrar de novo' }).click();
	await signIn(page, email, PASSWORD);
	await expect(page).toHaveURL(budget);
	await expect(budgetTitle(page)).toHaveValue('Óculos novos');
	await save(page);
	await page.reload();
	await expect(budgetTitle(page)).toHaveValue('Óculos novos');
});

test('outra conta na mesma aba não vê o que ficou por salvar', async ({ page, browser }) => {
	test.slow(); // Duas pessoas criam conta.
	const { address, customer } = await shop(page);
	const budget = await addBudget(page, customer, 'Óculos');
	const guest = await newPerson(browser);
	const email = newEmail();
	await guest.goto(await invite(page, address, email, 'Vendas'));
	await joinWithNewAccount(guest);
	await expect(guest).toHaveURL(address);
	await guest.context().close();

	await page.goto(budget);
	acceptLeaving(page);
	await budgetTitle(page).fill('Segredo da Ana');
	// Como se a sessão acabasse sem passar pelo "Sair", que apaga a cópia.
	await page.reload();
	await expect(budgetTitle(page)).toHaveValue('Segredo da Ana');
	await page.context().clearCookies();
	await page.goto(`/entrar?voltar=${encodeURIComponent(budget)}`);
	await signIn(page, email, PASSWORD);
	await expect(page).toHaveURL(budget);
	await expect(budgetTitle(page)).toHaveValue('Óculos');
	await expect(page.getByText('Recuperamos')).toHaveCount(0);

	await budgetTitle(page).fill('Segredo da Bia');
	await signOut(page);
	// O SvelteKit também guarda coisas aqui, como a rolagem.
	const kept = await page.evaluate(() => Object.keys(sessionStorage));
	expect(kept.filter((name) => name.startsWith('rascunho:'))).toEqual([]);
});

test('duas abas editando o mesmo orçamento', async ({ page }) => {
	const { customer } = await shop(page);
	const budget = await addBudget(page, customer, 'Óculos');
	const other = await page.context().newPage();
	await other.goto(budget);
	await expect(button(other, 'Salvar')).toBeVisible();
	await fillBudget(page, budget, [looseItem('Lente'), looseItem('Armação')]);

	await budgetTitle(other).fill('Óculos da Rita');
	await button(other, 'Salvar').click();
	const alert = other.getByRole('alert');
	await expect(alert).toContainText('Alguém salvou este orçamento enquanto você editava');
	await expect(alert).toContainText('2 itens, R$ 90,00');
	await expect(budgetTitle(other)).toHaveValue('Óculos da Rita');
	await save(other);
	await page.reload();
	await expect(budgetTitle(page)).toHaveValue('Óculos da Rita');
	await expect(page.getByLabel('Nome do item 1')).toHaveCount(0);
});

test('só com o teclado, do começo ao total', async ({ page }) => {
	const { address } = await shop(page);
	await addItem(page, address, { Nome: 'Tinta', Preço: '19,90' });
	const press = async (...keys: string[]) => {
		for (const key of keys) await page.keyboard.press(key);
	};
	await page.goto(`${address}/orcamentos`);
	await page.getByRole('link', { name: 'Novo orçamento' }).focus();
	await press('Enter');
	const customer = page.getByRole('combobox', { name: 'Cliente' });
	await customer.focus();
	await page.keyboard.type('central');
	await expect(page.getByRole('option', { name: 'Ótica Central' })).toBeVisible();
	await press('ArrowDown', 'Enter');
	await expect(customer).toHaveValue('Ótica Central');
	await press('Tab');
	await expect(page.getByLabel('Título')).toBeFocused();
	await page.keyboard.type('Pintura');
	await press('Enter');
	await expect(title(page)).toHaveText('Orçamento 1');

	const catalog = page.getByRole('combobox', { name: 'Adicionar do catálogo' });
	await catalog.focus();
	await page.keyboard.type('tinta');
	await expect(page.getByRole('option', { name: /Tinta/ })).toBeVisible();
	await press('ArrowDown', 'Enter');
	await expect(row(page, 1).getByLabel('Quantidade')).toBeFocused();
	await press('Control+A');
	await page.keyboard.type('2');
	await button(page, 'Adicionar item avulso').focus();
	await press('Enter');
	await expect(page.getByLabel('Nome do item 2')).toBeFocused();
	await page.keyboard.type('Frete');
	await row(page, 2).getByLabel('Preço').focus();
	await page.keyboard.type('10');
	await button(page, 'Subir Frete').focus();
	await press('Enter');
	await expect(button(page, 'Descer Frete')).toBeFocused();
	await expect(page.getByLabel('Nome do item 1')).toHaveValue('Frete');
	await expect(summary(page).locator('dd').last()).toHaveText('R$ 49,80');
	await button(page, 'Remover Frete').focus();
	await press('Enter');
	await expect(page.getByLabel('Nome do item 1')).toBeFocused();
	await expect(summary(page).locator('dd').last()).toHaveText('R$ 39,80');
	await press('Enter');
	await expect(page.getByText('Tudo salvo.')).toBeVisible();
});

test('200 itens: abrir, digitar e salvar', async ({ page }) => {
	test.slow();
	const { customer } = await shop(page);
	const budget = await addBudget(page, customer, 'Obra inteira');
	// Os maiores textos possíveis, para o envio passar do limite padrão do servidor do site.
	const items = Array.from({ length: 200 }, (_, index) =>
		looseItem(`${index + 1} ${'ã'.repeat(110)}`, { description: '€'.repeat(500) })
	);
	await fillBudget(page, budget, items);
	await page.goto(budget);
	await expect(page.getByLabel('Nome do item 200')).toBeVisible();
	await expect(page.getByText(/no máximo 200 itens/)).toBeVisible();

	// Do evento até a tela pintar, digitando na última linha.
	const name = page.getByLabel('Nome do item 200');
	const slowest = await name.evaluate(async (input: HTMLInputElement) => {
		const times: number[] = [];
		const text = input.value;
		for (let turn = 0; turn < 15; turn++) {
			const start = performance.now();
			input.value = `${text} ${turn}`;
			input.dispatchEvent(new InputEvent('input', { bubbles: true }));
			await new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve)));
			times.push(performance.now() - start);
		}
		return times.sort((a, b) => a - b)[Math.floor(times.length / 2)];
	});
	expect(slowest, 'mediana por tecla, em ms').toBeLessThan(200);
	await name.fill('Último');
	await save(page);
	await page.reload();
	await expect(name).toHaveValue('Último');
});

test('o que cada função pode fazer', async ({ page, browser }) => {
	test.slow(); // Três pessoas criam conta.
	const { address, customer } = await shop(page);
	await usePlan(page, address, 'team');

	const seller = await newPerson(browser);
	await seller.goto(await invite(page, address, newEmail(), 'Vendas'));
	await joinWithNewAccount(seller);
	await expect(seller).toHaveURL(address);
	const budget = await addBudget(seller, customer, 'Óculos');
	await button(seller, 'Adicionar item avulso').click();
	await seller.getByLabel('Nome do item 1').fill('Lente');
	await row(seller, 1).getByLabel('Preço').fill('45');
	await save(seller);
	await seller.context().close();

	const reader = await newPerson(browser);
	await reader.goto(await invite(page, address, newEmail(), 'Leitura'));
	await joinWithNewAccount(reader);
	await expect(reader).toHaveURL(address);
	await expect(reader.getByRole('link', { name: 'Novo orçamento' })).toHaveCount(0);
	await reader.goto(`${address}/orcamentos`);
	await expect(reader.getByRole('link', { name: 'Novo orçamento' })).toHaveCount(0);
	await names(reader).click();
	await expect(reader).toHaveURL(budget);
	await expect(reader.getByText('R$ 45,00').first()).toBeVisible();
	await expect(reader.getByRole('region', { name: 'Histórico' })).toContainText('Bia Souza');
	await expect(reader.locator('main').getByRole('button')).toHaveCount(0);
	await expect(reader.locator('main').getByRole('textbox')).toHaveCount(0);
	expect((await reader.goto(`${address}/orcamentos/novo`))?.status()).toBe(403);
	await reader.context().close();
});

test('um orçamento não abre pelo endereço de outra empresa', async ({ page }) => {
	const { address, customer } = await shop(page);
	const budget = await addBudget(page, customer, 'Óculos');
	const other = await createTenant(page, 'Oficina Beta');
	expect((await page.goto(budget.replace(address, other)))?.status()).toBe(404);
	await expect(title(page)).toHaveText('Página não encontrada');
	const id = customer.split('/').at(-1);
	expect((await page.goto(`${other}/orcamentos?cliente=${id}`))?.status()).toBe(404);
	await page.goto(`${other}/orcamentos`);
	await expect(page.getByText('Nenhum orçamento ainda')).toBeVisible();
});

test('todo o caminho num celular', async ({ page }) => {
	await page.setViewportSize({ width: 375, height: 700 });
	const { address, customer } = await shop(page);
	const fits = async (screen: string) => {
		const overflow = await page
			.locator('main')
			.evaluate((main) => main.scrollWidth - main.clientWidth);
		expect(overflow, screen).toBe(0);
	};
	const budget = await addBudget(page, customer, 'Óculos');
	await button(page, 'Adicionar item avulso').click();
	await page.getByLabel('Nome do item 1').fill('Lente');
	await row(page, 1).getByLabel('Preço').fill('45');
	await expect(summary(page).locator('dd').last()).toHaveText('R$ 45,00');
	await fits('orçamento');
	await save(page);
	await page.goto(`${address}/orcamentos`);
	await expect(page.getByRole('cell', { name: 'R$ 45,00' })).toBeVisible();
	await fits('lista');
	await names(page).click();
	await expect(page).toHaveURL(budget);
	await expect(page.getByLabel('Nome do item 1')).toHaveValue('Lente');
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });
	// O Playwright pula o conteúdo de <noscript> ao procurar por texto.
	const withoutScript = (page: Page) => page.locator('main noscript');

	test('começar, ler, buscar e arquivar', async ({ page }) => {
		const { address, customer } = await shop(page);
		await page.goto(`${address}/orcamentos/novo`);
		await expect(withoutScript(page)).toBeVisible();
		expect(await withoutScript(page).innerText()).toContain('o navegador precisa de JavaScript');
		const budget = await addBudget(page, customer, 'Óculos');
		await expect(withoutScript(page)).toBeVisible();
		expect(await withoutScript(page).innerText()).toContain('Para editar, o navegador precisa');
		await fillBudget(page, budget, [looseItem('Lente', { quantity: '1.5' })]);
		await page.goto(budget);
		await expect(page.getByText('1,5 un × R$ 45,00')).toBeVisible();
		await expect(page.getByText('R$ 67,50').first()).toBeVisible();

		await page.goto(`${address}/orcamentos`);
		await page.getByRole('searchbox', { name: 'Buscar' }).fill('nada disso');
		await button(page, 'Buscar').click();
		await expect(page.getByText('Nenhum resultado')).toBeVisible();
		await page.getByRole('searchbox', { name: 'Buscar' }).fill('oculos');
		await button(page, 'Buscar').click();
		await names(page).click();
		await button(page, 'Arquivar').click();
		await expect(page.getByText('Orçamento arquivado')).toBeVisible();
		await button(page, 'Excluir').click();
		await expect(page.getByRole('alert')).toContainText('Excluir o orçamento 1?');
		await button(page, 'Excluir orçamento').click();
		await expect(page.getByText('Orçamento excluído')).toBeVisible();
	});
});
