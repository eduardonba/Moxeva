import { beforeEach, describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { budget, BUDGET_ID } from '#lib/features/budgets/budget.fixture.js';
import type { BudgetDetails } from '#lib/features/budgets/budget.js';
import { tenantData } from '../../../../../../test/page-data.js';
import Page from './+page.svelte';

const show = (
	changes: Partial<BudgetDetails> = {},
	canWrite = true,
	result: object | null = null
) =>
	render(Page, {
		data: {
			...tenantData(canWrite ? ['budgets.write'] : []),
			budget: budget(changes),
			history: { items: [], page: 1, page_size: 25, total: 0 }
		},
		params: { slug: 'atelie-lume', id: BUDGET_ID },
		form: result as never
	});
const button = (name: string) => page.getByRole('button', { name, exact: true });

beforeEach(() => sessionStorage.clear());

describe('/t/[slug]/orcamentos/[id]', () => {
	it('quem pode mudar edita ali mesmo', async () => {
		await show();
		expect(document.title).toBe('Ateliê Lume: orçamento 12 — Moxeva');
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Orçamento 12');
		await expect
			.element(page.getByRole('textbox', { name: 'Título', exact: true }))
			.toHaveValue('Reforma da loja');
		for (const name of ['Duplicar', 'Arquivar', 'Excluir']) {
			await expect.element(button(name)).toBeEnabled();
		}
	});

	it('com mudanças por salvar, duplicar espera e diz por quê', async () => {
		await show();
		await page.getByRole('textbox', { name: 'Título', exact: true }).fill('Outro');
		await expect.element(button('Duplicar')).toBeDisabled();
		await expect
			.element(button('Duplicar'))
			.toHaveAccessibleDescription('Salve antes de duplicar.');
	});

	it('excluir diz que o número não volta', async () => {
		await show();
		await button('Excluir').click();
		await expect
			.element(page.getByRole('dialog', { name: 'Excluir o orçamento 12?' }))
			.toMatchTextContent(/número 12 não será usado de novo/);
	});

	it('excluir sem ter confirmado: a página pergunta', async () => {
		await show({}, true, { place: 'orcamento', confirming: true });
		await expect.element(page.getByRole('alert')).toMatchTextContent(/Excluir o orçamento 12\?/);
	});

	it('quem só lê vê tudo, sem nenhuma ação', async () => {
		const { container } = await show({ archived: true }, false);
		await expect.element(page.getByText('Reforma da loja')).toBeVisible();
		await expect.element(page.getByText('Arquivado', { exact: true })).toBeVisible();
		expect(container.querySelector('form, button, input, noscript')).toBeNull();
	});
});
