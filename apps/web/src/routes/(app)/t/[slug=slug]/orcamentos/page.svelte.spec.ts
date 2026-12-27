import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { tenantData } from '../../../../../test/page-data.js';
import Page from './+page.svelte';

const ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';
const HOME = '/t/atelie-lume/orcamentos';

const show = ({
	canWrite = true,
	deleted = false,
	q = '',
	filtered = false,
	archived = false
} = {}) =>
	render(Page, {
		data: {
			...tenantData(canWrite ? ['budgets.write'] : []),
			budgets: { items: [], page: 1, page_size: 25, total: 0 },
			query: { q, kind: undefined, archived: false, page: 1, customer: filtered ? ID : undefined },
			customer: filtered ? { id: ID, name: 'Ótica Central', archived } : undefined,
			deleted
		},
		params: { slug: 'atelie-lume' },
		form: null
	});
const link = (name: string) => page.getByRole('link', { name });

describe('/t/[slug]/orcamentos', () => {
	it('vazia, convida a fazer o primeiro', async () => {
		await show();
		expect(document.title).toBe('Ateliê Lume: orçamentos — Moxeva');
		await expect.element(page.getByText('Nenhum orçamento ainda')).toBeVisible();
		for (const name of ['Novo orçamento', 'Fazer um orçamento']) {
			await expect.element(link(name)).toHaveAttribute('href', `${HOME}/novo`);
		}
		expect(page.getByRole('combobox', { name: 'Tipo' }).query()).toBeNull();
	});

	it('filtra pela situação da proposta, e pelos arquivados', async () => {
		await show();
		const state = page.getByRole('combobox', { name: 'Situação' });
		const labels = [...state.element().querySelectorAll('option')].map((option) => option.label);
		expect(labels).toHaveLength(10);
		expect(labels.slice(0, 3)).toEqual(['Todas', 'Sem proposta', 'Aguardando resposta']);
		await expect.element(page.getByRole('combobox', { name: 'Mostrar' })).toHaveValue('');
	});

	it('quem só lê não vê como criar', async () => {
		await show({ canWrite: false });
		await expect.element(page.getByText('Nenhum orçamento ainda')).toBeVisible();
		expect(page.getByRole('link').query()).toBeNull();
	});

	it('uma busca sem resultado diz o que foi buscado', async () => {
		await show({ q: 'telhado' });
		await expect.element(page.getByText('Nada corresponde a “telhado”.')).toBeVisible();
	});

	it('filtrada por cliente, diz de quem é, como ver todos e começa um para ele', async () => {
		await show({ filtered: true });
		await expect
			.element(link('Ótica Central'))
			.toHaveAttribute('href', `/t/atelie-lume/clientes/${ID}`);
		await expect.element(link('Ver de todos os clientes')).toHaveAttribute('href', HOME);
		await expect
			.element(link('Novo orçamento'))
			.toHaveAttribute('href', `${HOME}/novo?cliente=${ID}`);
	});

	it('limpar a busca continua no mesmo cliente', async () => {
		await show({ filtered: true, q: 'telhado' });
		for (const name of ['Limpar', 'Limpar a busca']) {
			await expect
				.element(page.getByRole('link', { name, exact: true }))
				.toHaveAttribute('href', `${HOME}?cliente=${ID}`);
		}
	});

	it('cliente arquivado não recebe orçamento novo', async () => {
		await show({ filtered: true, archived: true });
		await expect.element(link('Ótica Central')).toBeVisible();
		expect(link('orçamento').query()).toBeNull();
	});

	it('confirma a exclusão que acabou de acontecer', async () => {
		await show({ deleted: true });
		await expect.element(page.getByText('Orçamento excluído')).toBeVisible();
	});
});
