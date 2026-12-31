import type { Page } from '@playwright/test';
import {
	addBudget,
	addCustomer,
	addItem,
	createTenant,
	expect,
	fill,
	invite,
	joinWithNewAccount,
	newEmail,
	newPerson,
	signUp,
	test,
	usePlan
} from './helpers.js';

const CPF = '529.982.247-25';

const title = (page: Page) => page.getByRole('heading', { level: 1 });
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const names = (page: Page) => page.getByRole('table').getByRole('link');

async function search(page: Page, text: string) {
	await page.getByRole('searchbox', { name: 'Buscar' }).fill(text);
	await button(page, 'Buscar').click();
	// A lista da busca anterior continua na tela até a resposta chegar.
	await expect(page).toHaveURL((url) => url.searchParams.get('busca') === text);
}

/** Uma pessoa com a própria empresa. */
async function owner(page: Page): Promise<string> {
	await signUp(page);
	return createTenant(page, 'Ateliê Lume');
}

test('a vida de um cliente', async ({ page }) => {
	const address = await owner(page);
	const list = `${address}/clientes`;
	await page.getByRole('link', { name: 'Cadastrar cliente' }).click();
	await expect(page).toHaveURL(`${list}/novo`);
	await fill(page, { Nome: 'Júlia Assunção', CPF: '52998224725', Cidade: 'Natal' });
	await page.getByLabel('Estado').selectOption('RN');
	await button(page, 'Cadastrar').click();
	await expect(title(page)).toHaveText('Júlia Assunção');
	await expect(page.getByText(CPF)).toBeVisible();
	await expect(page.getByText('Natal - RN')).toBeVisible();
	const customer = new URL(page.url()).pathname;
	await addCustomer(page, address, { Nome: 'Bruno' });

	await page.goto(list);
	await expect(names(page)).toHaveText(['Bruno', 'Júlia Assunção']);
	for (const typed of ['julia assuncao', CPF]) {
		await search(page, typed);
		await expect(names(page)).toHaveText(['Júlia Assunção']);
	}
	await names(page).click();
	await page.getByRole('link', { name: 'Editar' }).click();
	await page.getByLabel('Telefone').fill('(84) 3333-4444 ramal 2');
	await button(page, 'Salvar').click();
	await expect(page).toHaveURL(customer);
	await expect(page.getByRole('link', { name: '(84) 3333-4444 ramal 2' })).toHaveAttribute(
		'href',
		'tel:8433334444'
	);

	await page.getByText('Adicionar contato').click();
	await fill(page, { Nome: 'Zeca', Cargo: 'Compras' });
	await button(page, 'Adicionar').click();
	const contacts = page.getByRole('region', { name: 'Contatos' }).getByRole('listitem');
	await expect(contacts).toContainText('Zeca');
	await expect(page.getByText('Contato adicionado')).toBeVisible();
	await page.getByText('Editar Zeca').click();
	await contacts.getByLabel('Cargo').fill('Direção');
	await button(page, 'Salvar').click();
	await expect(contacts.getByText('Direção')).toBeVisible();
	await page.getByText('Editar Zeca').click();
	await button(page, 'Remover Zeca').click();
	await button(page, 'Remover contato').click();
	await expect(page.getByText('Nenhum contato cadastrado.')).toBeVisible();

	// Arquivar carrega a página de novo, e o contato começado fica.
	await page.getByText('Adicionar contato').click();
	await page.getByLabel('Nome').fill('Rita');
	await button(page, 'Arquivar').click();
	await expect(page.getByText('Cliente arquivado')).toBeVisible();
	await expect(button(page, 'Desarquivar')).toBeVisible();
	await expect(page.getByLabel('Nome')).toHaveValue('Rita');
	await page.goto(list);
	await expect(names(page)).toHaveText(['Bruno']);
	await page.getByLabel('Situação').selectOption({ label: 'Arquivados' });
	await expect(page).toHaveURL(/arquivados=1/);
	await names(page).click();
	await button(page, 'Desarquivar').click();
	await expect(button(page, 'Arquivar')).toBeVisible();
	await button(page, 'Excluir').click();
	await button(page, 'Excluir cliente').click();
	await expect(page).toHaveURL(`${list}?excluido=1`);
	await expect(page.getByText('Cliente excluído')).toBeVisible();
	await expect(names(page)).toHaveText(['Bruno']);
	expect((await page.goto(customer))?.status()).toBe(404);
});

test('duas abas editando o mesmo cliente', async ({ page }) => {
	const address = await owner(page);
	const customer = await addCustomer(page, address, { Nome: 'Bruno' });
	const other = await page.context().newPage();
	await page.goto(`${customer}/editar`);
	await other.goto(`${customer}/editar`);
	await page.getByLabel('Telefone').fill('(11) 98765-4321');
	await button(page, 'Salvar').click();
	await expect(page).toHaveURL(customer);

	await other.getByLabel('Observações').fill('Paga em dia.');
	await button(other, 'Salvar').click();
	const alert = other.getByRole('alert');
	await expect(alert).toContainText('Alguém salvou este cadastro enquanto você editava');
	await expect(alert).toContainText('(11) 98765-4321');
	await expect(other.getByLabel('Observações')).toHaveValue('Paga em dia.');
	await button(other, 'Salvar').click();
	await expect(other).toHaveURL(customer);
	await expect(other.getByText('Paga em dia.')).toBeVisible();
	await expect(other.getByText('(11) 98765-4321')).toHaveCount(0);
});

test('documento repetido leva ao cadastro arquivado', async ({ page }) => {
	const address = await owner(page);
	const first = await addCustomer(page, address, { Nome: 'Júlia Assunção', CPF });
	await button(page, 'Arquivar').click();
	await expect(button(page, 'Desarquivar')).toBeVisible();

	await page.goto(`${address}/clientes/novo`);
	await fill(page, { Nome: 'Julia', CPF });
	await button(page, 'Cadastrar').click();
	await expect(page.getByRole('alert')).toContainText('O outro cadastro está arquivado');
	await expect(page.getByLabel('CPF')).toHaveAttribute('aria-invalid', 'true');
	await expect(page.getByLabel('Nome')).toHaveValue('Julia');
	await page.getByRole('link', { name: 'Abrir o cadastro que já existe' }).click();
	await expect(page).toHaveURL(first);
	await button(page, 'Desarquivar').click();
	await expect(button(page, 'Arquivar')).toBeVisible();
});

test('o que cada função pode fazer', async ({ page, browser }) => {
	test.slow(); // Três pessoas criam conta.
	const address = await owner(page);
	await usePlan(page, address, 'team');
	await addItem(page, address, { Nome: 'Armação', Preço: '10' });
	const forbidden = async (guest: Page, path: string) => {
		expect((await guest.goto(path))?.status(), path).toBe(403);
	};

	const seller = await newPerson(browser);
	await seller.goto(await invite(page, address, newEmail(), 'Vendas'));
	await joinWithNewAccount(seller);
	await expect(seller).toHaveURL(address);
	const customer = await addCustomer(seller, address, { Nome: 'Bruno' });
	await seller.goto(`${address}/catalogo`);
	await expect(seller.getByRole('link', { name: 'Novo item' })).toHaveCount(0);
	await names(seller).click();
	await expect(title(seller)).toHaveText('Armação');
	await expect(seller.locator('main').getByRole('button')).toHaveCount(0);
	await forbidden(seller, `${address}/catalogo/novo`);
	await seller.context().close();

	const reader = await newPerson(browser);
	await reader.goto(await invite(page, address, newEmail(), 'Leitura'));
	await joinWithNewAccount(reader);
	await expect(reader).toHaveURL(address);
	await expect(reader.getByRole('link', { name: 'Cadastrar cliente' })).toHaveCount(0);
	await reader.goto(`${address}/clientes`);
	await expect(reader.getByRole('link', { name: 'Novo cliente' })).toHaveCount(0);
	await names(reader).click();
	await expect(title(reader)).toHaveText('Bruno');
	await expect(reader.locator('main').getByRole('button')).toHaveCount(0);
	await forbidden(reader, `${address}/clientes/novo`);
	await forbidden(reader, `${customer}/editar`);
	await reader.context().close();
});

test('um cliente não abre pelo endereço de outra empresa', async ({ page }) => {
	const address = await owner(page);
	const customer = await addCustomer(page, address, { Nome: 'Bruno' });
	const other = await createTenant(page, 'Oficina Beta');
	const wrong = customer.replace(address, other);
	for (const path of [wrong, `${wrong}/editar`]) {
		expect((await page.goto(path))?.status()).toBe(404);
		await expect(title(page)).toHaveText('Página não encontrada');
	}
	await page.goto(`${other}/clientes`);
	await expect(page.getByText('Nenhum cliente ainda')).toBeVisible();
});

test('cliente com orçamento só pode ser arquivado', async ({ page }) => {
	const address = await owner(page);
	const customer = await addCustomer(page, address, { Nome: 'Bruno' });
	await expect(button(page, 'Excluir')).toBeVisible();
	const budget = await addBudget(page, customer, 'Óculos');
	await page.goto(customer);
	await expect(button(page, 'Arquivar')).toBeVisible();
	await expect(button(page, 'Excluir')).toHaveCount(0);
	await expect(page.getByText('Já está em um orçamento')).toBeVisible();
	await button(page, 'Arquivar').click();
	await expect(button(page, 'Desarquivar')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Novo orçamento' })).toHaveCount(0);

	// O orçamento continua valendo, e só não dá para começar outro.
	await page.goto(budget);
	await button(page, 'Duplicar').click();
	await expect(page.getByRole('alert')).toContainText('O cliente está arquivado');
	await button(page, 'Excluir').click();
	await button(page, 'Excluir orçamento').click();
	await expect(page.getByText('Orçamento excluído')).toBeVisible();
	await page.goto(customer);
	await expect(button(page, 'Excluir')).toBeVisible();
});

test('só com o teclado, sem perder o foco', async ({ page }) => {
	const address = await owner(page);
	await addCustomer(page, address, { Nome: 'Bruno' });
	await page.goto(`${address}/clientes`);
	const box = page.getByRole('searchbox', { name: 'Buscar' });
	await box.focus();
	await page.keyboard.type('brun');
	await page.keyboard.press('Enter');
	await expect(page).toHaveURL(/busca=brun/);
	await expect(box).toBeFocused();

	await names(page).focus();
	await page.keyboard.press('Enter');
	await expect(title(page)).toHaveText('Bruno');
	await page.getByRole('link', { name: 'Editar' }).focus();
	await page.keyboard.press('Enter');
	await expect(title(page)).toHaveText('Editar cliente');
	await page.getByLabel('Nome').focus();
	await page.keyboard.type(' Lima');
	await page.keyboard.press('Enter');
	await expect(title(page)).toHaveText('Bruno Lima');

	await button(page, 'Arquivar').focus();
	await page.keyboard.press('Enter');
	await expect(button(page, 'Desarquivar')).toBeFocused();
	await button(page, 'Excluir').focus();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(button(page, 'Excluir')).toBeFocused();
	await page.keyboard.press('Enter');
	await button(page, 'Excluir cliente').focus();
	await page.keyboard.press('Enter');
	await expect(page.getByText('Cliente excluído')).toBeVisible();
});

test.describe('sem JavaScript', () => {
	test.use({ javaScriptEnabled: false });

	test('todo o caminho de um cliente', async ({ page }) => {
		const address = await owner(page);
		const list = `${address}/clientes`;
		await page.goto(`${list}/novo`);
		await page.getByLabel('CPF ou CNPJ').fill('529.982.247-26');
		await button(page, 'Cadastrar').click();
		await expect(page.locator('[aria-invalid="true"]')).toHaveCount(2);
		await expect(page.getByLabel('CPF ou CNPJ')).toHaveValue('529.982.247-26');
		await addCustomer(page, address, { Nome: 'Bruno' });
		await addCustomer(page, address, { Nome: 'Júlia Assunção', 'CPF ou CNPJ': CPF });

		await page.goto(list);
		await page.getByLabel('Tipo').selectOption({ label: 'Empresa' });
		await button(page, 'Buscar').click();
		await expect(page.getByText('Nenhum resultado')).toBeVisible();
		await page.getByRole('link', { name: 'Limpar a busca' }).click();
		await search(page, 'assuncao');
		await expect(names(page)).toHaveText(['Júlia Assunção']);
		await names(page).click();
		await page.getByRole('link', { name: 'Editar' }).click();
		await page.getByLabel('Cidade').fill('Natal');
		await button(page, 'Salvar').click();
		await expect(page.getByText('Natal')).toBeVisible();

		await page.getByText('Adicionar contato').click();
		await button(page, 'Adicionar').click();
		await expect(page.getByLabel('Nome')).toHaveAttribute('aria-invalid', 'true');
		await page.getByLabel('Nome').fill('Zeca');
		await button(page, 'Adicionar').click();
		await expect(page.getByRole('status')).toHaveText('Contato adicionado');
		await page.getByText('Editar Zeca').click();
		// Sem JavaScript não há diálogo: o botão da lista já envia.
		await button(page, 'Remover Zeca').click();
		await expect(page.getByRole('status')).toHaveText('Contato removido');

		await button(page, 'Arquivar').click();
		await expect(page.getByRole('status')).toHaveText('Cliente arquivado');
		await button(page, 'Desarquivar').click();
		// Sem janela, quem pergunta é a página: um toque só não apaga.
		await button(page, 'Excluir').click();
		await expect(page.getByRole('alert')).toContainText('Excluir Júlia Assunção?');
		await page.getByRole('link', { name: 'Cancelar' }).click();
		await expect(page.getByRole('alert')).toHaveCount(0);
		await button(page, 'Excluir').click();
		await button(page, 'Excluir cliente').click();
		await expect(page).toHaveURL(`${list}?excluido=1`);
		await expect(page.getByText('Cliente excluído')).toBeVisible();
		await expect(names(page)).toHaveText(['Bruno']);
	});
});
