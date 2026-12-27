import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { BudgetSummary } from './budget.js';
import BudgetTable from './BudgetTable.svelte';

const reforma: BudgetSummary = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed5',
	number: 12,
	title: 'Reforma da loja',
	customer: { id: '01a29fd5-236a-75ed-9575-d0b687496ed2', name: 'Ótica Central', archived: false },
	total: '1234.50',
	valid_until: null,
	state: 'none',
	archived: false,
	// Já é dia 26 em Londres, e ainda 25 em São Paulo.
	created_at: '2026-12-26T01:30:00Z'
};
const show = (more: object = {}, changes: Partial<BudgetSummary> = {}) =>
	render(BudgetTable, {
		budgets: [{ ...reforma, ...changes }],
		href: (id: string) => `/t/lume/orcamentos/${id}`,
		...more
	});

describe('BudgetTable', () => {
	it('mostra número, título, cliente, data e total, com o total à direita', async () => {
		await page.viewport(1280, 800);
		await show();
		await expect
			.element(page.getByRole('link', { name: 'Reforma da loja' }))
			.toHaveAttribute('href', `/t/lume/orcamentos/${reforma.id}`);
		for (const name of ['12', 'Ótica Central', '25/12/2026']) {
			await expect.element(page.getByRole('cell', { name, exact: true })).toBeVisible();
		}
		const total = page.getByRole('cell', { name: /^R\$\s1\.234,50$/ });
		await expect.element(total).toBeVisible();
		expect(getComputedStyle(total.element()).textAlign).toBe('right');
	});

	it.each([
		['none', 'Sem proposta'],
		['draft', 'Rascunho'],
		['sent', 'Enviada'],
		['viewed', 'Visualizada'],
		['approved', 'Aprovada'],
		['rejected', 'Recusada'],
		['expired', 'Vencida'],
		['canceled', 'Cancelada']
	] as const)('situação %s', async (state, name) => {
		await page.viewport(1280, 800);
		await show({}, { state });
		await expect.element(page.getByRole('cell', { name, exact: true })).toBeVisible();
	});

	it('no celular ficam título e total, com o resto embaixo do título', async () => {
		await page.viewport(375, 800);
		await show();
		await expect.element(page.getByRole('cell')).toHaveLength(2);
		await expect.element(page.getByText('Nº 12 · Ótica Central · 25/12/2026')).toBeVisible();
		await expect.element(page.getByRole('cell').first()).toMatchTextContent(/Sem proposta/);
	});

	it('na página do cliente, o nome dele não se repete', async () => {
		await page.viewport(1280, 800);
		await show({ showCustomer: false });
		await expect.element(page.getByRole('link', { name: 'Reforma da loja' })).toBeVisible();
		expect(page.getByText('Ótica Central').query()).toBeNull();
	});

	it('cabe em 375 px com os maiores textos e o maior valor', async () => {
		await page.viewport(375, 800);
		const long = 'W'.repeat(120);
		const { container } = await show(
			{},
			{ title: long, customer: { ...reforma.customer, name: long }, total: '999999999999.99' }
		);
		await expect.element(page.getByRole('link', { name: long })).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
