import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import CatalogTable from './CatalogTable.svelte';
import type { CatalogItem } from './item.js';

const item: CatalogItem = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	kind: 'product',
	code: 'AB-1',
	name: 'Armação leve',
	description: null,
	unit: 'un',
	unit_price: '1234.50',
	revision: 1,
	archived: false,
	in_use: false,
	created_at: '2026-12-24T12:00:00Z',
	updated_at: '2026-12-24T12:00:00Z'
};
const show = (changes: Partial<CatalogItem> = {}) =>
	render(CatalogTable, {
		items: [{ ...item, ...changes }],
		href: (id: string) => `/t/lume/catalogo/${id}`
	});

describe('CatalogTable', () => {
	it('mostra nome, tipo, código, unidade e preço, com o preço à direita', async () => {
		await page.viewport(1280, 800);
		await show();
		await expect
			.element(page.getByRole('link', { name: 'Armação leve' }))
			.toHaveAttribute('href', `/t/lume/catalogo/${item.id}`);
		for (const name of ['Produto', 'AB-1', 'un']) {
			await expect.element(page.getByRole('cell', { name, exact: true })).toBeVisible();
		}
		const price = page.getByRole('cell', { name: /1\.234,50/ });
		await expect.element(price).toHaveStyle({ textAlign: 'right' });
	});

	it('no celular, o preço continua à vista, e o nome longo não alarga a página', async () => {
		await page.viewport(375, 800);
		const { container } = await show({ name: 'W'.repeat(120), unit_price: '999999999999.99' });
		await expect.element(page.getByText(/999\.999\.999\.999,99/)).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
