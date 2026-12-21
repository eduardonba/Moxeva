import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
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
});
