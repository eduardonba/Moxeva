import Buildings from 'phosphor-svelte/lib/Buildings';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import EmptyHarness from './EmptyHarness.test.svelte';
import { EmptyState } from './index.js';

describe('EmptyState', () => {
	it('mostra título num heading e a descrição', async () => {
		await render(EmptyHarness);
		await expect.element(page.getByRole('heading', { name: 'Nenhum cliente ainda' })).toBeVisible();
		await expect.element(page.getByText('Cadastre o primeiro cliente.')).toBeVisible();
		await expect.element(page.getByRole('button')).not.toBeInTheDocument();
	});

	it('o título segue o nível de quem usa, para a página não pular de h1 para h3', async () => {
		await render(EmptyState, {
			icon: Buildings,
			level: 2,
			title: 'Sua empresa está pronta',
			description: 'Tudo certo.'
		});
		await expect
			.element(page.getByRole('heading', { level: 2 }))
			.toHaveTextContent('Sua empresa está pronta');
	});

	it('mostra a ação quando passada', async () => {
		await render(EmptyHarness, { withAction: true });
		await expect.element(page.getByRole('button', { name: 'Novo cliente' })).toBeVisible();
	});
});
