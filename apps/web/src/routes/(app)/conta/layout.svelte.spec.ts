import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Layout from './+layout.svelte';

vi.mock('$app/state', () => ({ page: { route: { id: '/(app)/conta/seguranca' } } }));

const me = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	name: 'Ana',
	email: 'ana@exemplo.com',
	tenants: [],
	last_tenant: null
};
const children = createRawSnippet(() => ({ render: () => '<p>Conteúdo da página</p>' }));

describe('área da conta', () => {
	it('tem marca, menu da pessoa e abas com a página atual marcada', async () => {
		await render(Layout, { data: { me }, params: {}, children });
		await expect.element(page.getByRole('link', { name: 'Moxeva' })).toHaveAttribute('href', '/');
		await expect.element(page.getByRole('button', { name: 'Menu da conta de Ana' })).toBeVisible();
		const tabs = page.getByRole('navigation', { name: 'Conta' });
		const current = tabs.getByRole('link', { name: 'Segurança' });
		await expect.element(current).toHaveAttribute('aria-current', 'page');
		const other = tabs.getByRole('link', { name: 'Minha conta' });
		await expect.element(other).toHaveAttribute('href', '/conta');
		await expect.element(other).not.toHaveAttribute('aria-current');
		await expect.element(page.getByRole('main').getByText('Conteúdo da página')).toBeVisible();
	});
});
