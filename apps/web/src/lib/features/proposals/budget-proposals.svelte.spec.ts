import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { budget } from '#lib/features/budgets/budget.fixture.js';
import type { BudgetDetails } from '#lib/features/budgets/budget.js';
import BudgetProposals from './BudgetProposals.svelte';

type Version = BudgetDetails['proposals'][number];
const version = (number: number, state: Version['state']): Version => ({
	id: `01a29fd5-236a-75ed-9575-d0b68749600${number}`,
	version: number,
	state,
	total: '45.00',
	sent_at: state === 'draft' ? null : '2026-12-24T17:30:00Z',
	closed_at: null
});
const show = (changes: Partial<BudgetDetails> = {}, more: object = {}) =>
	render(BudgetProposals, {
		budget: budget(changes),
		href: (id: string) => `/t/lume/propostas/${id}`,
		canWrite: true,
		dirty: false,
		onresult: vi.fn(),
		...more
	});
const button = () => page.getByRole('button');

describe('BudgetProposals', () => {
	it('sem nenhuma, convida a criar', async () => {
		await show();
		await expect.element(page.getByText('Nenhuma proposta ainda.')).toBeVisible();
		await expect.element(button()).toHaveTextContent('Criar proposta');
	});

	it('com mudanças por salvar, espera e diz por quê', async () => {
		await show({}, { dirty: true });
		await expect.element(button()).toBeDisabled();
		await expect.element(button()).toHaveAccessibleDescription('Salve antes de criar a proposta.');
	});

	it('lista as versões com situação e total', async () => {
		await show({ proposals: [version(1, 'rejected'), version(2, 'viewed')] });
		await expect
			.element(page.getByRole('link', { name: 'Versão 2' }))
			.toHaveAttribute('href', '/t/lume/propostas/01a29fd5-236a-75ed-9575-d0b687496002');
		const rows = page.getByRole('listitem');
		await expect
			.element(rows.nth(0))
			.toMatchTextContent(/Versão 2.*Visualizada.*24\/12\/2026.*45,00/);
		await expect.element(rows.nth(1)).toMatchTextContent(/Versão 1.*Recusada/);
		await expect.element(button()).toHaveTextContent('Criar nova versão');
	});

	it('o rascunho que sobra depois de outra versão aprovada não mostra total', async () => {
		await show({
			locked: true,
			proposals: [version(1, 'approved'), { ...version(2, 'draft'), total: null }]
		});
		const rows = page.getByRole('listitem');
		await expect.element(rows.nth(0)).toMatchTextContent(/Versão 2.*Rascunho/);
		await expect.element(rows.nth(0)).not.toMatchTextContent(/R\$/);
		await expect.element(rows.nth(1)).toMatchTextContent(/Versão 1.*45,00/);
	});

	it('com um rascunho, abre o que existe', async () => {
		await show({ proposals: [version(1, 'draft')] });
		await expect
			.element(page.getByRole('link', { name: 'Abrir rascunho' }))
			.toHaveAttribute('href', '/t/lume/propostas/01a29fd5-236a-75ed-9575-d0b687496001');
		expect(button().query()).toBeNull();
	});

	it.each([
		['aprovado', { locked: true, proposals: [version(1, 'approved')] }, {}],
		['arquivado', { archived: true }, {}],
		['para quem só lê', {}, { canWrite: false }]
	] as const)('%s, não cria outra', async (_, changes, more) => {
		await show(changes as Partial<BudgetDetails>, more);
		await expect.element(page.getByRole('heading', { name: 'Propostas' })).toBeVisible();
		expect(button().query()).toBeNull();
	});
});
