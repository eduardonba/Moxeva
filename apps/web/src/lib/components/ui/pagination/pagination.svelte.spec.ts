import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { Pagination } from './index.js';
import PaginationHarness from './PaginationHarness.test.svelte';

describe('Pagination', () => {
	it('marca a página atual e tem rótulo de navegação', async () => {
		await render(PaginationHarness, { initial: 3 });
		await expect.element(page.getByRole('navigation', { name: 'Paginação' })).toBeVisible();
		await expect
			.element(page.getByRole('button', { name: 'Página 3' }))
			.toHaveAttribute('aria-current', 'page');
	});

	it('Próxima e Anterior mudam a página', async () => {
		await render(PaginationHarness, { initial: 1 });
		await page.getByRole('button', { name: 'Próxima' }).click();
		await expect.element(page.getByTestId('page')).toHaveTextContent('2');
		await page.getByRole('button', { name: 'Anterior' }).click();
		await expect.element(page.getByTestId('page')).toHaveTextContent('1');
	});

	it('Anterior fica desabilitado na primeira e Próxima na última', async () => {
		await render(PaginationHarness, { initial: 10 });
		await expect.element(page.getByRole('button', { name: 'Próxima' })).toBeDisabled();
		await page.getByRole('button', { name: 'Página 1' }).click();
		await expect.element(page.getByRole('button', { name: 'Anterior' })).toBeDisabled();
	});

	it('lista vazia (total 0) não mostra nada nem quebra a página', async () => {
		await render(PaginationHarness, { total: 0 });
		await expect.element(page.getByTestId('page')).toBeVisible();
		expect(page.getByRole('navigation').query()).toBeNull();
	});

	it('página além do fim marca a última', async () => {
		await render(PaginationHarness, { initial: 9, total: 3 });
		await expect
			.element(page.getByRole('button', { name: 'Página 3' }))
			.toHaveAttribute('aria-current', 'page');
		await expect.element(page.getByRole('button', { name: 'Próxima' })).toBeDisabled();
		await page.getByRole('button', { name: 'Anterior' }).click();
		await expect.element(page.getByTestId('page')).toHaveTextContent('2');
	});
});

describe('Pagination com href', () => {
	const props = { page: 1, total: 3, href: (target: number) => `/lista?pagina=${target}` };

	it('as páginas são links, e a atual está marcada', async () => {
		await render(Pagination, { ...props, page: 2 });
		const current = page.getByRole('link', { name: 'Página 2' });
		await expect.element(current).toHaveAttribute('aria-current', 'page');
		await expect.element(current).toHaveAttribute('href', '/lista?pagina=2');
		await expect
			.element(page.getByRole('link', { name: 'Página 3' }))
			.not.toHaveAttribute('aria-current');
		await expect
			.element(page.getByRole('link', { name: 'Anterior' }))
			.toHaveAttribute('href', '/lista?pagina=1');
		await expect
			.element(page.getByRole('link', { name: 'Próxima' }))
			.toHaveAttribute('href', '/lista?pagina=3');
		expect(page.getByRole('button').elements()).toHaveLength(0);
	});

	it('com 7 itens cabe na largura útil de um celular de 375 px', async () => {
		const { container } = await render(Pagination, { ...props, page: 5, total: 10 });
		container.style.width = '343px';
		const nav = page.getByRole('navigation').element();
		expect(nav.scrollWidth).toBeLessThanOrEqual(nav.clientWidth);
		await expect.element(page.getByRole('link', { name: 'Anterior' })).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Próxima' })).toBeVisible();
	});

	it('Anterior na primeira e Próxima na última são anunciadas como desabilitadas', async () => {
		const { rerender } = await render(Pagination, props);
		const previous = page.getByRole('link', { name: 'Anterior' });
		const next = page.getByRole('link', { name: 'Próxima' });
		await expect.element(previous).toHaveAttribute('aria-disabled', 'true');
		await expect.element(previous).not.toHaveAttribute('href');
		await expect.element(next).not.toHaveAttribute('aria-disabled');
		await rerender({ ...props, page: 3 });
		await expect.element(previous).toHaveAttribute('href', '/lista?pagina=2');
		await expect.element(next).toHaveAttribute('aria-disabled', 'true');
	});
});
