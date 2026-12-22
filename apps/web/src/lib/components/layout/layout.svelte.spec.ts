import { afterEach, describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { Breadcrumbs } from './index.js';
import ShellHarness from './ShellHarness.test.svelte';

afterEach(async () => {
	document.cookie = 'moxeva-theme=; Path=/; Max-Age=0';
	delete document.documentElement.dataset.theme;
	await page.viewport(1280, 800);
});

describe('Sidebar', () => {
	it('item ativo por prefixo; o pai não fica ativo', async () => {
		await page.viewport(1280, 800);
		await render(ShellHarness, { currentPath: '/t/x/clientes/123' });
		const nav = page.getByRole('navigation', { name: 'Navegação principal' });
		await expect
			.element(nav.getByRole('link', { name: 'Clientes' }))
			.toHaveAttribute('aria-current', 'page');
		await expect
			.element(nav.getByRole('link', { name: 'Início' }))
			.not.toHaveAttribute('aria-current');
	});

	it('a 375px o menu só aparece pelo botão e fecha com Esc', async () => {
		await page.viewport(375, 812);
		await render(ShellHarness, { currentPath: '/t/x' });
		expect(page.getByRole('link', { name: 'Clientes' }).query()).toBeNull();

		await page.getByRole('button', { name: 'Abrir menu' }).click();
		const sheet = page.getByRole('dialog', { name: 'Menu' });
		await expect.element(sheet.getByRole('link', { name: 'Clientes' })).toBeVisible();

		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
	});

	it('entre 768 e 1023px mostra só ícones, com o rótulo acessível', async () => {
		await page.viewport(800, 800);
		const { container } = await render(ShellHarness, { currentPath: '/t/x' });
		const link = page
			.getByRole('navigation', { name: 'Navegação principal' })
			.getByRole('link', { name: 'Clientes' });
		await expect.element(link).toBeVisible();
		const aside = container.querySelector('aside')!;
		expect(aside.getBoundingClientRect().width).toBe(64);
	});
});

describe('Header', () => {
	it('empresa com 200 caracteres não estoura a 375px nem cobre o usuário', async () => {
		await page.viewport(375, 812);
		const company = 'Marcenaria e Reformas do Bairro Alto '.repeat(6).slice(0, 200);
		await render(ShellHarness, { currentPath: '/t/x', company });
		await expect.element(page.getByTestId('user')).toBeVisible();

		const root = document.documentElement;
		expect(root.scrollWidth).toBeLessThanOrEqual(root.clientWidth);
		const companyBox = page.getByTestId('company').element().getBoundingClientRect();
		const userBox = page.getByTestId('user').element().getBoundingClientRect();
		expect(companyBox.right).toBeLessThanOrEqual(userBox.left);
		expect(userBox.right).toBeLessThanOrEqual(375);
	});

	it('a 375px o tema se troca pelo menu, e o seletor do cabeçalho acompanha', async () => {
		await page.viewport(375, 812);
		await render(ShellHarness, { currentPath: '/t/x' });
		expect(page.getByRole('radiogroup', { name: 'Tema' }).query()).toBeNull();

		await page.getByRole('button', { name: 'Abrir menu' }).click();
		const sheet = page.getByRole('dialog', { name: 'Menu' });
		await sheet.getByRole('radio', { name: 'Escuro' }).click();
		expect(document.documentElement.dataset.theme).toBe('dark');

		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
		await page.viewport(700, 400);
		await expect
			.element(page.getByRole('radio', { name: 'Escuro' }))
			.toHaveAttribute('aria-checked', 'true');
	});
});

describe('PageHeader', () => {
	it('título de 200 caracteres não estoura a 375px e guarda o texto completo', async () => {
		await page.viewport(375, 812);
		const long = 'Proposta comercial para reforma completa '.repeat(5).slice(0, 200);
		await render(ShellHarness, { currentPath: '/t/x', title: long });
		const heading = page.getByRole('heading', { level: 1 });
		await expect.element(heading).toHaveAttribute('title', long);
		const root = document.documentElement;
		expect(root.scrollWidth).toBeLessThanOrEqual(root.clientWidth);
		const box = (heading.element() as HTMLElement).getBoundingClientRect();
		expect(box.right).toBeLessThanOrEqual(375);
	});
});

describe('Breadcrumbs', () => {
	it('fica num nav "Trilha" e marca o último item', async () => {
		await render(Breadcrumbs, {
			items: [{ label: 'Clientes', href: '/t/x/clientes' }, { label: 'Ateliê Lume' }]
		});
		const trail = page.getByRole('navigation', { name: 'Trilha' });
		await expect.element(trail.getByRole('link', { name: 'Clientes' })).toBeVisible();
		await expect.element(trail.getByText('Ateliê Lume')).toHaveAttribute('aria-current', 'page');
	});
});
