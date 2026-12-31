import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { runAdminCommand, runTenantSql } from './database.js';
import {
	addBudget,
	addCustomer,
	addItem,
	callApi,
	createTenant,
	expect,
	fillBudget,
	fillCustomers,
	invite,
	joinWithNewAccount,
	looseItem,
	newEmail,
	newPerson,
	PASSWORD,
	png,
	readLink,
	readyBudget,
	sendProposal,
	signUp,
	test,
	usePlan
} from './helpers.js';

/** Verifica a tela nos dois temas e em duas larguras. */
async function check(page: Page, screen: string) {
	// Sem isto o axe mede as cores no meio da transição entre os temas.
	await page.emulateMedia({ reducedMotion: 'reduce' });
	for (const width of [1280, 375]) {
		await page.setViewportSize({ width, height: 800 });
		for (const theme of ['light', 'dark']) {
			await page.evaluate((value) => (document.documentElement.dataset.theme = value), theme);
			const { violations } = await new AxeBuilder({ page })
				.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
				.analyze();
			expect(violations, `${screen}, ${theme}, ${width}px`).toEqual([]);
		}
		// Na área logada quem rola é o <main>, e o que sobra num diálogo não aparece no documento.
		const overflow = await page.evaluate(() => {
			const boxes = [document.documentElement, ...document.querySelectorAll('main, [role=dialog]')];
			return Math.max(...boxes.map((box) => box.scrollWidth - box.clientWidth));
		});
		expect(overflow, `rolagem horizontal em ${screen}, ${width}px`).toBe(0);
	}
}

test('telas públicas, com e sem erros', async ({ page }) => {
	test.slow(); // São 32 análises do axe: 8 telas, 2 temas e 2 larguras.
	await page.goto('/');
	await check(page, 'início');
	for (const [path, submit] of [
		['/entrar', 'Entrar'],
		['/cadastro', 'Continuar'],
		['/recuperar-senha', 'Enviar link']
	] as const) {
		await page.goto(path);
		await check(page, path);
		await page.getByRole('button', { name: submit }).click();
		await expect(page.locator('[aria-invalid="true"]').first()).toBeFocused();
		await check(page, `${path} com erro`);
	}
	await page.goto('/cadastro/confirmar?token=invalido');
	await check(page, 'link inválido');
});

test('telas abertas pelo link do e-mail', async ({ page }) => {
	const email = newEmail();
	await page.goto('/cadastro');
	await page.getByLabel('E-mail').fill(email);
	await page.getByRole('button', { name: 'Continuar' }).click();
	await expect(page.getByRole('heading', { name: 'Confira seu e-mail' })).toBeVisible();
	await check(page, 'confira seu e-mail');
	await page.goto(await readLink(email, '/cadastro/confirmar'));
	await page.getByRole('button', { name: 'Criar conta' }).click();
	await expect(page.getByLabel('Seu nome')).toBeFocused();
	await check(page, 'criar senha com erros');
});

test('área da conta', async ({ page }) => {
	await signUp(page);
	await page.goto('/conta');
	await check(page, '/conta');
	await page.goto('/conta/seguranca');
	await check(page, '/conta/seguranca');
	await page.getByRole('button', { name: /Menu da conta/ }).click();
	await expect(page.getByRole('menu')).toBeVisible();
	await check(page, 'menu da conta');
});

test('empresas', async ({ page }) => {
	test.slow(); // São 28 análises do axe: 7 telas, 2 temas e 2 larguras.
	await signUp(page);
	await check(page, 'criar empresa');
	await page.getByRole('button', { name: 'Criar empresa' }).click();
	await expect(page.getByLabel('Nome da empresa')).toBeFocused();
	await check(page, 'criar empresa com erro');
	await page.goto('/empresas');
	await check(page, 'lista vazia');

	const name = 'Marcenaria e Reformas do Bairro Alto '.repeat(3).slice(0, 80);
	const address = await createTenant(page, name);
	await check(page, 'início da empresa');
	await page.getByRole('button', { name: /^Trocar de empresa/ }).click();
	await expect(page.getByRole('menu')).toBeVisible();
	await check(page, 'seletor aberto');
	await page.goto(`${address}/configuracoes`);
	await check(page, 'configurações');
	await page.goto('/empresas');
	await check(page, 'lista de empresas');
});

test('convite, em cada situação', async ({ page, browser }) => {
	test.slow(); // São 24 análises do axe: 6 telas, 2 temas e 2 larguras.
	await signUp(page);
	const name = 'Marcenaria e Reformas do Bairro Alto '.repeat(3).slice(0, 80);
	const address = await createTenant(page, name);
	await usePlan(page, address, 'team');
	const email = newEmail();
	const link = await invite(page, address, email, 'Vendas');

	const guest = await newPerson(browser);
	await guest.goto(link);
	await check(guest, 'convite sem conta');
	await guest.getByRole('button', { name: 'Criar conta e entrar' }).click();
	await expect(guest.getByLabel('Seu nome')).toBeFocused();
	await check(guest, 'convite sem conta, com erros');

	const connected = await newPerson(browser);
	const known = await signUp(connected);
	await connected.goto(link);
	await expect(connected.getByRole('button', { name: /^Sair e usar/ })).toBeVisible();
	await check(connected, 'convite para outro e-mail');

	const second = await invite(page, address, known, 'Leitura');
	await connected.goto(second);
	await expect(connected.getByRole('button', { name: 'Aceitar convite' })).toBeVisible();
	await check(connected, 'convite para aceitar');
	await guest.goto(second);
	await expect(guest.getByRole('link', { name: 'Entrar para aceitar' })).toBeVisible();
	await check(guest, 'convite de quem já tem conta');
	await guest.goto('/convite?token=invalido');
	await check(guest, 'convite que não funciona mais');
	await connected.context().close();
	await guest.context().close();
});

test('painel e logo', async ({ page, browser }) => {
	test.slow(); // São 28 análises do axe: 7 telas, 2 temas e 2 larguras.
	await signUp(page);
	const name = 'Marcenaria e Reformas do Bairro Alto '.repeat(3).slice(0, 80);
	const address = await createTenant(page, name);
	const customer = await addCustomer(page, address, { Nome: 'W'.repeat(120) });
	await page.goto(address);
	await check(page, 'início com o primeiro passo feito');

	await page.goto(`${address}/configuracoes`);
	const logo = (buffer: Buffer) => ({ name: 'logo.png', mimeType: 'image/png', buffer });
	await page.getByLabel('Escolher imagem').setInputFiles(logo(Buffer.from('nada')));
	await page.getByRole('button', { name: 'Enviar imagem' }).click();
	await expect(page.getByLabel('Escolher imagem')).toHaveAttribute('aria-invalid', 'true');
	await check(page, 'configurações com a logo recusada');
	await page.getByLabel('Escolher imagem').setInputFiles(logo(png(1200, 100, [30, 90, 200])));
	await page.getByRole('button', { name: 'Enviar imagem' }).click();
	await expect(page.getByText('Logo atualizada')).toBeVisible();
	await check(page, 'configurações com logo');

	const budget = await addBudget(page, customer, 'Reforma');
	await fillBudget(page, budget, [looseItem('Lente', { unit_price: '99999999999.99' })]);
	const sent = await sendProposal(page, budget);
	await page.goto(sent.address);
	await expect(page.getByRole('article').getByRole('img')).toBeVisible();
	await check(page, 'folha com logo');
	const client = await newPerson(browser);
	await client.goto(sent.link);
	await expect(client.getByRole('article').getByRole('img')).toBeVisible();
	await check(client, 'folha com logo para o cliente');

	await page.goto(address);
	await page.getByText('Ver os números').click();
	await page.locator('figure svg[aria-label]').scrollIntoViewIfNeeded();
	await check(page, 'painel');
	await client.goto(`/p/${'x'.repeat(43)}/pdf`);
	await check(client, 'PDF que não pode ser entregue');
});

test('auditoria', async ({ page }) => {
	test.slow(); // São 12 análises do axe: 3 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	await addCustomer(page, address, { Nome: 'W'.repeat(120) });
	const audit = `${address}/configuracoes/auditoria`;
	await page.goto(audit);
	await expect(page.getByRole('link', { name: 'W'.repeat(120) })).toBeVisible();
	await check(page, 'auditoria');
	await page.goto(`${audit}?assunto=proposals`);
	await expect(page.getByText('Nada corresponde aos filtros escolhidos.')).toBeVisible();
	await check(page, 'auditoria sem resultado');
	await page.goto(`${audit}?de=2027-01-31&ate=2027-01-01`);
	await expect(page.getByLabel('Até')).toHaveAttribute('aria-invalid', 'true');
	await check(page, 'auditoria com erro na data');
});

test('membros', async ({ page, browser }) => {
	test.slow(); // São 20 análises do axe: 5 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	await usePlan(page, address, 'team');
	const guest = await newPerson(browser);
	await guest.goto(await invite(page, address, newEmail(), 'Leitura'));
	await joinWithNewAccount(guest, 'Bia '.repeat(20).trim());
	await expect(guest).toHaveURL(address);
	await guest.context().close();
	await invite(page, address, newEmail(), 'Administrador');

	await page.goto(`${address}/membros`);
	await check(page, 'membros');
	await page.getByText('Gerenciar').click();
	await check(page, 'gerenciar aberto');
	await page.getByRole('button', { name: /^Remover/ }).click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await check(page, 'diálogo de remover');
	await page.keyboard.press('Escape');
	await page.getByRole('button', { name: 'Enviar convite', exact: true }).click();
	await expect(page.getByLabel('E-mail')).toBeFocused();
	await check(page, 'convidar com erro');
	await page.goto('/empresas');
	await check(page, 'suas empresas com a saída');
});

test('plano', async ({ page }) => {
	test.slow(); // São 44 análises do axe: 11 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const plan = `${address}/configuracoes/plano`;
	await page.goto(plan);
	await check(page, 'plano, longe dos limites');
	const customer = await fillCustomers(page, address, 40);
	await invite(page, address, newEmail(), 'Vendas');
	await page.goto(plan);
	await expect(page.getByText('Perto do limite')).toBeVisible();
	await expect(page.getByText('No limite', { exact: true })).toBeVisible();
	await check(page, 'plano, perto e no limite');
	await page.goto(`${address}/clientes/novo`);
	await expect(page.getByRole('note')).toBeVisible();
	await check(page, 'novo cliente com o aviso');
	await page.goto(`${address}/orcamentos/novo`);
	await expect(page.getByRole('note')).toBeVisible();
	await check(page, 'novo orçamento com o aviso');
	await page.goto(`${address}/membros`);
	await page.getByLabel('E-mail').fill(newEmail());
	await page.getByRole('button', { name: 'Enviar convite', exact: true }).click();
	await expect(page.getByRole('main').getByRole('alert')).toBeVisible();
	await check(page, 'membros com o aviso e a recusa');

	for (let i = 1; i <= 8; i++) {
		await sendProposal(page, await readyBudget(page, customer, `Orçamento ${i}`));
	}
	const [, id] = (await readyBudget(page, customer, 'Mais um')).split('/orcamentos/');
	const draft = await callApi<{ id: string }>(page, 'POST', `${address}/budgets/${id}/proposals`);
	await page.goto(`${address}/propostas/${draft.id}`);
	await expect(page.getByRole('note')).toBeVisible();
	await check(page, 'rascunho com o aviso');
	await page.goto(customer);
	await page.getByRole('button', { name: 'Arquivar' }).click();
	await expect(page.getByRole('button', { name: 'Desarquivar' })).toBeVisible();
	await fillCustomers(page, address, 1);
	await page.reload();
	await expect(page.getByRole('note')).toBeVisible();
	await check(page, 'cliente arquivado com o aviso');

	await usePlan(page, address, 'team');
	await page.goto(plan);
	// Só com o teclado: descer abre a pergunta com o foco dentro dela, e Escape devolve o foco.
	const lower = page.getByRole('button', { name: 'Mudar para o Grátis' });
	await page.setViewportSize({ width: 1280, height: 800 });
	await lower.focus();
	await page.keyboard.press('Enter');
	const dialog = page.getByRole('dialog', { name: 'Mudar para o Grátis?' });
	await expect(dialog).toBeVisible();
	expect(await dialog.evaluate((box) => box.contains(document.activeElement))).toBe(true);
	await check(page, 'pergunta de descer');
	await page.setViewportSize({ width: 1280, height: 800 });
	await page.keyboard.press('Escape');
	await expect(dialog).toBeHidden();
	await usePlan(page, address, 'free');
	for (let i = 0; i < 2; i++) {
		const body = { email: newEmail(), role: 'viewer' };
		await callApi(page, 'POST', `${address}/invitations`, body);
	}
	runTenantSql(
		address,
		"UPDATE subscriptions SET next_plan_on = date_trunc('month', app_today()::timestamp)::date;"
	);
	await page.goto(plan);
	await expect(page.getByText('Acima do limite')).toBeVisible();
	await check(page, 'plano, acima do limite');
	await usePlan(page, address, 'team');
	await page.reload();
	// Enviado direto, como antes de o JavaScript carregar.
	await page
		.locator('form[action="?/descer"]')
		.first()
		.evaluate((form: HTMLFormElement) => {
			form.submit();
		});
	await expect(page.getByRole('main').getByRole('alert')).toContainText('Mudar para o');
	await check(page, 'pergunta de descer na página');
	await usePlan(page, address, 'free');
	await page.goto(plan);
	await expect(page.getByRole('button', { name: 'Continuar no Equipe' })).toBeVisible();
	await check(page, 'plano com a troca marcada');
});

test('clientes', async ({ page }) => {
	test.slow(); // São 44 análises do axe: 11 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const list = `${address}/clientes`;
	await page.goto(list);
	await check(page, 'clientes, vazia');
	await page.goto(`${list}/novo`);
	await page.getByRole('button', { name: 'Cadastrar' }).click();
	await expect(page.getByLabel('Nome')).toBeFocused();
	await check(page, 'novo cliente com erro');

	const customer = await addCustomer(page, address, {
		Nome: 'W'.repeat(120),
		CPF: '529.982.247-25',
		'E-mail': `${'w'.repeat(60)}@exemplo.com`,
		Telefone: '(11) 98765-4321',
		Rua: 'Rua das Laranjeiras',
		Cidade: 'São Paulo',
		Observações: 'W'.repeat(300)
	});
	await check(page, 'cliente');
	await page.getByText('Adicionar contato').click();
	await page.getByRole('button', { name: 'Adicionar' }).click();
	await expect(page.getByLabel('Nome')).toBeFocused();
	await check(page, 'novo contato com erro');
	const form = page.locator('form', { has: page.getByRole('button', { name: 'Adicionar' }) });
	await form.getByLabel('Nome').fill('Z'.repeat(120));
	await form.getByLabel('E-mail').fill('z@exemplo.com');
	await form.getByLabel('Telefone').fill('(11) 3333-4444');
	await form.getByRole('button', { name: 'Adicionar' }).click();
	await expect(page.getByRole('listitem').filter({ hasText: 'ZZZ' })).toBeVisible();
	await page.getByText(/^Editar Z/).click();
	await check(page, 'contato aberto');
	await page.getByRole('button', { name: 'Excluir' }).click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await check(page, 'diálogo de excluir');
	// Enviado direto, como antes de o JavaScript carregar.
	await page
		.locator('form[action="?/excluir"]')
		.first()
		.evaluate((form: HTMLFormElement) => {
			form.submit();
		});
	await expect(page.getByRole('alert')).toContainText('não dá para desfazer');
	await check(page, 'pergunta antes de excluir');

	await page.goto(list);
	await check(page, 'clientes');
	await page.goto(`${list}?busca=${'x'.repeat(120)}`);
	await check(page, 'clientes, busca sem resultado');

	const other = await page.context().newPage();
	await other.goto(`${customer}/editar`);
	await page.goto(`${customer}/editar`);
	await other.getByLabel('Rua').fill('W'.repeat(120));
	await other.getByRole('button', { name: 'Salvar' }).click();
	await expect(other).toHaveURL(customer);
	await other.close();
	await page.getByRole('button', { name: 'Salvar' }).click();
	await expect(page.getByRole('alert')).toContainText('Alguém salvou');
	await check(page, 'cliente que outra pessoa salvou');
	await page.goto(`${list}/novo`);
	await page.getByLabel('Nome').fill('Ana');
	await page.getByLabel('CPF').fill('52998224725');
	await page.getByRole('button', { name: 'Cadastrar' }).click();
	await expect(page.getByRole('alert')).toContainText('Abrir o cadastro que já existe');
	await check(page, 'documento repetido');
});

test('catálogo', async ({ page }) => {
	test.slow(); // São 20 análises do axe: 5 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const list = `${address}/catalogo`;
	await page.goto(list);
	await check(page, 'catálogo, vazio');
	await page.goto(`${list}/novo`);
	await page.getByRole('button', { name: 'Cadastrar' }).click();
	await expect(page.getByLabel('Nome')).toBeFocused();
	await check(page, 'novo item com erro');
	await addItem(page, address, {
		Nome: 'W'.repeat(120),
		Código: 'W'.repeat(40),
		Preço: '999.999.999.999,99',
		Descrição: 'W'.repeat(300)
	});
	await check(page, 'catálogo');
	await page.getByRole('link', { name: /^WWW/ }).click();
	await expect(page.getByRole('button', { name: 'Arquivar' })).toBeVisible();
	await check(page, 'item');
	await page.getByRole('button', { name: 'Arquivar' }).click();
	await expect(page.getByRole('button', { name: 'Desarquivar' })).toBeVisible();
	await page.goto(`${list}?arquivados=1`);
	await check(page, 'catálogo, arquivados');
});

test('orçamentos: listas e começo', async ({ page }) => {
	test.slow(); // São 28 análises do axe: 7 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const list = `${address}/orcamentos`;
	const button = (name: string) => page.getByRole('button', { name, exact: true });
	await page.goto(list);
	await check(page, 'orçamentos, vazia');

	await page.goto(`${list}/novo`);
	await button('Continuar').click();
	await expect(page.locator('[aria-invalid="true"]').first()).toBeFocused();
	await check(page, 'novo orçamento com erro');
	const customerField = page.getByRole('combobox', { name: 'Cliente' });
	await customerField.fill('W'.repeat(120));
	await expect(page.getByRole('option', { name: /^Cadastrar/ })).toBeVisible();
	await check(page, 'busca de cliente sem resultado');
	await page.getByRole('option', { name: /^Cadastrar/ }).click();
	await expect(button('Pessoa')).toBeFocused();
	await check(page, 'pessoa ou empresa');

	const customer = await addCustomer(page, address, { Nome: 'W'.repeat(120) });
	await addBudget(page, customer, 'W'.repeat(120));
	await expect(button('Salvar')).toBeVisible();
	await check(page, 'orçamento sem itens');
	await page.goto(list);
	await check(page, 'orçamentos');
	await page.goto(customer);
	await check(page, 'cliente com orçamento');
});

test('orçamentos: editor', async ({ page }) => {
	test.slow(); // São 28 análises do axe: 7 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const button = (name: string) => page.getByRole('button', { name, exact: true });
	const customer = await addCustomer(page, address, { Nome: 'W'.repeat(120) });
	await addItem(page, address, { Nome: 'W'.repeat(120), Preço: '999.999.999.999,99' });
	const budget = await addBudget(page, customer, 'W'.repeat(120));
	const long = { description: 'W'.repeat(500), unit: 'W'.repeat(12) };
	await fillBudget(
		page,
		budget,
		[
			looseItem('W'.repeat(120), { ...long, unit_price: '499999999999.99' }),
			looseItem('Lente', { discount: { kind: 'percent', value: '10.00' } })
		],
		{ notes: 'W'.repeat(300), valid_until: '2020-01-31' }
	);
	await page.goto(budget);
	await expect(page.getByLabel('Nome do item 2')).toHaveValue('Lente');
	await check(page, 'orçamento');
	await page.getByRole('combobox', { name: 'Adicionar do catálogo' }).click();
	await expect(page.getByRole('option', { name: /^WWW/ })).toBeVisible();
	await check(page, 'busca no catálogo');
	await page.keyboard.press('Escape');

	await page.getByLabel('Nome do item 2').fill('');
	// Sem um dos números a conta para, e os totais antigos continuam na tela.
	const quantity = page.getByLabel('Quantidade').nth(1);
	await quantity.fill('');
	await button('Salvar').click();
	await expect(page.getByRole('alert')).toContainText('Confira o item 2');
	await check(page, 'orçamento com erro');
	await quantity.fill('1');
	await page.setViewportSize({ width: 1280, height: 800 }); // No celular o menu fica fechado.
	await page.getByRole('link', { name: 'Clientes', exact: true }).first().click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await check(page, 'sair sem salvar');
	await button('Continuar editando').click();

	// Alguém salva em outra aba.
	const other = await page.context().newPage();
	await other.goto(address);
	await fillBudget(other, budget, [looseItem('Z'.repeat(120))], { notes: 'Z'.repeat(300) });
	await other.close();
	await page.getByLabel('Nome do item 2').fill('Lente fina');
	await button('Salvar').click();
	await expect(page.getByRole('alert')).toContainText('Alguém salvou este orçamento');
	await check(page, 'orçamento que outra pessoa salvou');
	page.on('dialog', (dialog) => void dialog.accept());
	await page.goto(budget);
	await expect(page.getByText('Recuperamos o que você não tinha salvado.')).toBeVisible();
	await check(page, 'orçamento recuperado');
	await button('Descartar').click();
	await button('Excluir').click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await check(page, 'excluir orçamento');
});

test('propostas: a empresa', async ({ page, browser }) => {
	test.slow(); // São 32 análises do axe: 8 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(page, 'Ateliê Lume');
	const button = (name: string) => page.getByRole('button', { name, exact: true });
	const list = `${address}/propostas`;
	await page.goto(list);
	await check(page, 'propostas, vazia');
	const customer = await addCustomer(page, address, { Nome: 'W'.repeat(120) });
	const budget = await addBudget(page, customer, 'W'.repeat(120));
	await fillBudget(page, budget, [
		looseItem('W'.repeat(120), { description: 'W'.repeat(500), unit_price: '99999999999.99' })
	]);
	await page.goto(budget);
	await button('Criar proposta').click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Proposta 1');
	await check(page, 'rascunho de proposta');
	// Sem validade não dá para enviar.
	await button('Gerar link').click();
	await button('Gerar link').last().click();
	await expect(page.locator('[aria-invalid="true"]').first()).toBeVisible();
	await check(page, 'rascunho com erro');

	const long = { intro: 'W'.repeat(300), terms: 'W'.repeat(300) };
	const other = await addBudget(page, customer, 'Outro');
	await fillBudget(page, other, [looseItem('Lente')]);
	const sent = await sendProposal(page, other, long);
	await page.goto(sent.address);
	await expect(button('Copiar link')).toBeVisible();
	await check(page, 'proposta enviada');
	await button('Marcar como recusada').click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await check(page, 'registrar recusa');
	await page.keyboard.press('Escape');

	const client = await newPerson(browser);
	await client.goto(sent.link);
	await client.getByRole('link', { name: 'Recusar', exact: true }).click();
	await client.getByLabel('Seu nome').fill('W'.repeat(80));
	await client.getByLabel('Motivo (opcional)').fill('W'.repeat(300));
	await client.getByRole('button', { name: 'Confirmar recusa' }).click();
	await expect(client.getByText(/^Proposta recusada por/)).toBeVisible();
	await client.context().close();
	await page.reload();
	await expect(page.getByText(/^Recusada pelo link por/).first()).toBeVisible();
	await check(page, 'proposta recusada');
	await page.goto(other);
	await check(page, 'orçamento com proposta');
	await page.goto(list);
	await check(page, 'propostas');
});

test('proposta: o cliente', async ({ page, browser }) => {
	test.slow(); // São 28 análises do axe: 7 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(
		page,
		'Marcenaria e Reformas do Bairro Alto '.repeat(3).slice(0, 80)
	);
	const customer = await addCustomer(page, address, { Nome: 'W'.repeat(120) });
	const budget = await addBudget(page, customer, 'W'.repeat(120));
	await fillBudget(page, budget, [
		looseItem('W'.repeat(120), { description: 'W'.repeat(500), unit_price: '99999999999.99' }),
		looseItem('Lente', { discount: { kind: 'percent', value: '10.00' } })
	]);
	const { link } = await sendProposal(page, budget, {
		intro: 'W'.repeat(300),
		terms: 'W'.repeat(300)
	});
	await page.goto(link);
	await expect(page.getByText('Você está vendo como o cliente.')).toBeVisible();
	await check(page, 'proposta vista por alguém da empresa');

	const client = await newPerson(browser);
	const origin = new URL(page.url()).origin;
	await client.context().addCookies([{ name: 'moxeva-theme', value: 'dark', url: origin }]);
	await client.goto(link);
	// Um papel não muda de cor com o tema de quem o abre.
	await expect(client.locator('html')).toHaveAttribute('data-theme', 'light');
	await check(client, 'proposta para o cliente');
	await client.getByRole('link', { name: 'Recusar', exact: true }).click();
	await check(client, 'recusar');
	await client.goto(`${link}?resposta=aprovar`);
	await client.getByRole('button', { name: 'Confirmar aprovação' }).click();
	await expect(client.getByText('Informe seu nome.')).toBeVisible();
	await check(client, 'aprovar com erro');
	await client.getByLabel('Seu nome').fill('W'.repeat(80));
	await client.getByRole('button', { name: 'Confirmar aprovação' }).click();
	await expect(client.getByText(/^Proposta aprovada por/)).toBeVisible();
	await check(client, 'proposta aprovada');
	await client.goto('/p/inventado');
	await check(client, 'link que não vale');
	await page.goto(budget);
	await expect(page.getByText(/Este é o conteúdo que o cliente aprovou/)).toBeVisible();
	await check(page, 'orçamento aprovado');
});

test('administração e empresa suspensa', async ({ page, browser }) => {
	test.slow(); // São 48 análises do axe: 12 telas, 2 temas e 2 larguras.
	await signUp(page);
	const address = await createTenant(
		page,
		'Marcenaria e Reformas do Bairro Alto '.repeat(3).slice(0, 80)
	);
	const slug = address.split('/').at(-1)!;
	const customer = await addCustomer(page, address, { Nome: 'W'.repeat(120) });
	const budget = await readyBudget(page, customer, 'W'.repeat(120));
	const proposal = await sendProposal(page, budget);

	const boss = await newPerson(browser);
	runAdminCommand('grant', await signUp(boss));
	await boss.goto('/admin');
	await check(boss, 'entrar na administração');
	await boss.getByLabel('Senha', { exact: true }).fill('não é esta senha');
	await boss.getByRole('button', { name: 'Entrar', exact: true }).click();
	await expect(boss.getByRole('alert')).toHaveText('Senha incorreta.');
	await check(boss, 'entrar na administração com erro');
	await boss.getByLabel('Senha', { exact: true }).fill(PASSWORD);
	await boss.getByRole('button', { name: 'Entrar', exact: true }).click();
	await expect(boss.getByRole('heading', { level: 1, name: 'Empresas' })).toBeVisible();
	await check(boss, 'empresas');
	await boss.goto('/admin?busca=nenhuma+empresa+tem+este+nome');
	await check(boss, 'empresas, nenhuma encontrada');
	await boss.goto(`/admin/empresas/${slug}`);
	await boss.getByRole('button', { name: 'Suspender empresa' }).click();
	await expect(boss.locator('[aria-invalid="true"]').first()).toBeFocused();
	await check(boss, 'suspender com erro');
	await boss.getByLabel('Motivo', { exact: true }).selectOption({ label: 'Uso indevido' });
	await boss.getByLabel('Endereço da empresa').fill(slug);
	await boss.getByRole('button', { name: 'Suspender empresa' }).click();
	await expect(boss.getByText(/^Suspensa desde/)).toBeVisible();
	await check(boss, 'empresa suspensa, na administração');
	await boss.goto('/admin/registros');
	await check(boss, 'registros');
	await boss.context().close();

	for (const path of ['/empresas', address, `${address}/configuracoes`, proposal.address]) {
		await page.goto(path);
		await check(page, `${path}, suspensa`);
	}
	await page.goto(`${address}/clientes/novo`);
	await expect(page.getByRole('heading', { name: 'A empresa está suspensa' })).toBeVisible();
	await check(page, 'cadastro numa empresa suspensa');
});
