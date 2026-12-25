import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { tenantData } from '../../../../../test/page-data.js';
import Page from './+page.svelte';

const show = (canWrite = true, done?: 'Item cadastrado' | 'Item excluído') =>
	render(Page, {
		data: {
			...tenantData(canWrite ? ['catalog.write'] : []),
			items: { items: [], page: 1, page_size: 25, total: 0 },
			query: { q: '', kind: undefined, archived: false, page: 1 },
			done
		},
		params: { slug: 'atelie-lume' },
		form: null
	});

describe('/t/[slug]/catalogo', () => {
	it('vazio, convida a cadastrar o primeiro item', async () => {
		await show();
		expect(document.title).toBe('Ateliê Lume: catálogo — Moxeva');
		for (const name of ['Novo item', 'Cadastrar item']) {
			await expect
				.element(page.getByRole('link', { name }))
				.toHaveAttribute('href', '/t/atelie-lume/catalogo/novo');
		}
	});

	it('quem só lê não vê como cadastrar', async () => {
		await show(false);
		await expect.element(page.getByText('O catálogo está vazio')).toBeVisible();
		expect(page.getByRole('link').query()).toBeNull();
	});

	it('confirma o que acabou de acontecer', async () => {
		await show(true, 'Item cadastrado');
		await expect.element(page.getByText('Item cadastrado')).toBeVisible();
	});
});
