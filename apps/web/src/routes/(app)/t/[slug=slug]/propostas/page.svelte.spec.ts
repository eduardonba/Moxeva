import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { ProposalSummary } from '#lib/features/proposals/proposal.js';
import { PROPOSAL_ID, proposalSummary } from '#lib/features/proposals/proposal.fixture.js';
import { tenantData } from '../../../../../test/page-data.js';
import Page from './+page.svelte';

const HOME = '/t/atelie-lume/propostas';

const show = (items: ProposalSummary[] = [], state?: 'open', deleted = false) =>
	render(Page, {
		data: {
			...tenantData<never>(),
			proposals: { items, page: 1, page_size: 25, total: items.length },
			query: { q: '', kind: undefined, archived: false, page: 1, state },
			deleted
		},
		params: { slug: 'atelie-lume' },
		form: null
	});

describe('/t/[slug]/propostas', () => {
	it('vazia, diz de onde elas vêm e leva aos orçamentos', async () => {
		await show();
		expect(document.title).toBe('Ateliê Lume: propostas — Moxeva');
		await expect.element(page.getByText('Nenhuma proposta ainda')).toBeVisible();
		await expect.element(page.getByText('Elas nascem de um orçamento.')).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Ver orçamentos' }))
			.toHaveAttribute('href', '/t/atelie-lume/orcamentos');
	});

	it('cada linha abre a proposta', async () => {
		await show([proposalSummary()]);
		await expect.element(page.getByRole('status')).toHaveTextContent('1 proposta');
		await expect
			.element(page.getByRole('link', { name: 'Reforma da loja' }))
			.toHaveAttribute('href', `${HOME}/${PROPOSAL_ID}`);
	});

	it('filtra pelas situações, e não separa arquivados', async () => {
		await show([], 'open');
		const state = page.getByRole('combobox', { name: 'Situação' });
		await expect.element(state).toHaveValue('open');
		const labels = [...state.element().querySelectorAll('option')].map((option) => option.label);
		expect(labels).toEqual([
			'Todas',
			'Aguardando resposta',
			'Rascunho',
			'Enviada',
			'Visualizada',
			'Aprovada',
			'Recusada',
			'Vencida',
			'Cancelada'
		]);
		expect(page.getByRole('combobox', { name: 'Mostrar' }).query()).toBeNull();
		await expect
			.element(page.getByRole('link', { name: 'Limpar', exact: true }))
			.toHaveAttribute('href', HOME);
	});

	it('confirma a exclusão que acabou de acontecer', async () => {
		await show([], undefined, true);
		await expect.element(page.getByText('Rascunho excluído')).toBeVisible();
	});
});
