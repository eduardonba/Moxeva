import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { budget, item } from './budget.fixture.js';
import BudgetHistory from './BudgetHistory.svelte';
import BudgetView from './BudgetView.svelte';

const text = (container: Element) => container.textContent.replace(/\s+/g, ' ');

describe('BudgetView', () => {
	it('mostra itens, descontos e totais, sem nenhum campo', async () => {
		const { container } = await render(BudgetView, {
			budget: budget({
				valid_until: '2027-01-31',
				notes: 'Entrega em 5 dias.',
				items: [
					item({
						quantity: '1.5',
						unit: 'h',
						discount: { kind: 'percent', value: '7.50' },
						total: '62.44'
					})
				],
				subtotal: '62.44',
				discount_total: '2.44',
				total: '60.00'
			}),
			customerHref: '/t/lume/clientes/x'
		});
		await expect
			.element(page.getByRole('link', { name: 'Ótica Central' }))
			.toHaveAttribute('href', '/t/lume/clientes/x');
		expect(text(container)).toContain('1,5 h × R$ 45,00, com desconto de 7,5%');
		for (const part of ['31/01/2027', 'Entrega em 5 dias.', 'R$ 62,44', 'R$ 2,44', 'R$ 60,00']) {
			expect(text(container)).toContain(part);
		}
		expect(container.querySelector('input, textarea, button, form')).toBeNull();
	});

	it('sem itens, diz isso', async () => {
		await render(BudgetView, {
			budget: budget({ items: [], subtotal: '0.00', total: '0.00' }),
			customerHref: '/x'
		});
		await expect.element(page.getByText('Nenhum item.')).toBeVisible();
	});

	it('cabe em 375 px com os maiores textos e valores', async () => {
		await page.viewport(375, 800);
		const long = 'W'.repeat(120);
		const { container } = await render(BudgetView, {
			budget: budget({
				title: long,
				items: [item({ name: long, unit: 'W'.repeat(12), total: '999999999999.99' })]
			}),
			customerHref: '/x'
		});
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});

describe('BudgetHistory', () => {
	it('diz quem, o quê e quando, no horário de São Paulo', async () => {
		const { container } = await render(BudgetHistory, {
			history: {
				items: [
					{
						action: 'updated',
						by: 'Ana',
						at: '2026-12-26T01:30:00Z',
						fields: ['items', 'discount'],
						total: { from: '45.00', to: '74.03' },
						copied_from: null
					}
				],
				page: 1,
				page_size: 25,
				total: 30
			},
			href: (number: number) => `?pagina=${number}`
		});
		await expect.element(page.getByRole('region', { name: 'Histórico' })).toBeVisible();
		expect(text(container)).toContain(
			'Ana mudou itens e desconto. Total de R$ 45,00 para R$ 74,03. 25/12/2026, 22:30'
		);
		await expect
			.element(page.getByRole('navigation', { name: 'Páginas do histórico' }))
			.toBeVisible();
	});
});
