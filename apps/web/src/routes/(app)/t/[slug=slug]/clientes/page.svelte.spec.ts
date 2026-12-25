import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { tenantData } from '../../../../../test/page-data.js';
import Page from './+page.svelte';

const show = ({ canWrite = true, deleted = false } = {}) =>
	render(Page, {
		data: {
			...tenantData(canWrite ? ['customers.write'] : []),
			customers: { items: [], page: 1, page_size: 25, total: 0 },
			query: { q: '', kind: undefined, archived: false, page: 1 },
			deleted
		},
		params: { slug: 'atelie-lume' },
		form: null
	});

describe('/t/[slug]/clientes', () => {
	it('vazia, convida a cadastrar o primeiro', async () => {
		await show();
		expect(document.title).toBe('Ateliê Lume: clientes — Moxeva');
		await expect.element(page.getByRole('search')).toBeVisible();
		for (const name of ['Novo cliente', 'Cadastrar cliente']) {
			await expect
				.element(page.getByRole('link', { name }))
				.toHaveAttribute('href', '/t/atelie-lume/clientes/novo');
		}
	});

	it('quem só lê não vê como cadastrar', async () => {
		await show({ canWrite: false });
		await expect.element(page.getByText('Nenhum cliente ainda')).toBeVisible();
		expect(page.getByRole('link').query()).toBeNull();
	});

	it('confirma a exclusão que acabou de acontecer', async () => {
		await show({ deleted: true });
		await expect.element(page.getByText('Cliente excluído')).toBeVisible();
	});
});
