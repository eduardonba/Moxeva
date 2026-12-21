import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import EmptyHarness from './EmptyHarness.test.svelte';

describe('EmptyState', () => {
	it('mostra título num heading e a descrição', async () => {
		await render(EmptyHarness);
		await expect.element(page.getByRole('heading', { name: 'Nenhum cliente ainda' })).toBeVisible();
		await expect.element(page.getByText('Cadastre o primeiro cliente.')).toBeVisible();
		await expect.element(page.getByRole('button')).not.toBeInTheDocument();
	});

	it('mostra a ação quando passada', async () => {
		await render(EmptyHarness, { withAction: true });
		await expect.element(page.getByRole('button', { name: 'Novo cliente' })).toBeVisible();
	});
});
