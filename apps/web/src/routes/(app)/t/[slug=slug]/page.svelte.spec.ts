import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { dashboard } from '#lib/features/dashboard/dashboard.fixture.js';
import type { Dashboard } from '#lib/features/dashboard/dashboard.js';
import { tenantData } from '../../../../test/page-data.js';
import Page from './+page.svelte';

type Permission = 'members.manage' | 'customers.write' | 'budgets.write';

const data = (permissions: Permission[], panel: Dashboard | undefined) => ({
	...tenantData(permissions),
	period: '30d' as const,
	dashboard: panel
});
const renderPage = (permissions: Permission[], panel: Dashboard | undefined) =>
	render(Page, { data: data(permissions, panel), params: { slug: 'atelie-lume' }, form: null });

const fresh = dashboard({
	started: false,
	customers: 0,
	budgets: { count: 0, total: '0.00' },
	open: { count: 0, total: '0.00' },
	approved: { count: 0, total: '0.00' },
	closed: 0,
	conversion: null,
	activities: []
});
const link = (name: string) => page.getByRole('link', { name });

describe('início da empresa', () => {
	it('saúda a pessoa e diz em que empresa ela está e com qual função', async () => {
		await renderPage([], dashboard());
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Olá, Ana');
		await expect.element(page.getByText('Ateliê Lume · Dono')).toBeVisible();
	});

	it('mostra o painel e onde trocar o período', async () => {
		await renderPage(['budgets.write'], dashboard());
		await expect.element(page.getByText('Clientes ativos hoje')).toBeVisible();
		await expect.element(link('12 meses')).toHaveAttribute('href', '/t/atelie-lume?periodo=12m');
		await expect.element(link('Novo orçamento')).toBeVisible();
		await expect
			.element(page.getByRole('heading', { name: 'Atividades recentes' }))
			.toBeInTheDocument();
	});

	it('empresa nova vê os próximos passos, e não um painel de zeros', async () => {
		const { container } = await renderPage(['customers.write', 'budgets.write'], fresh);
		await expect.element(page.getByText('Cadastre um cliente')).toBeVisible();
		await expect
			.element(link('Cadastrar cliente'))
			.toHaveAttribute('href', '/t/atelie-lume/clientes/novo');
		await expect
			.element(link('Novo orçamento'))
			.toHaveAttribute('href', '/t/atelie-lume/orcamentos/novo');
		expect(container.querySelector('dl, table, figure, nav')).toBeNull();
	});

	it('oferece convidar pessoas só a quem pode', async () => {
		const { rerender } = await renderPage(['members.manage'], fresh);
		await expect
			.element(link('Convidar pessoas'))
			.toHaveAttribute('href', '/t/atelie-lume/membros');
		await rerender({ data: data([], fresh) });
		await expect.element(link('Convidar pessoas')).not.toBeInTheDocument();
	});

	it('leitura não vê botões que não pode usar', async () => {
		await renderPage([], dashboard());
		expect(link('Novo orçamento').query()).toBeNull();
	});

	it('se o painel falhar, avisa e oferece tentar de novo no mesmo período', async () => {
		const { container } = await render(Page, {
			data: { ...data(['budgets.write'], undefined), period: '90d' },
			params: { slug: 'atelie-lume' },
			form: null
		});
		await expect
			.element(page.getByText('Não foi possível carregar os números agora'))
			.toBeVisible();
		await expect
			.element(link('Tentar de novo'))
			.toHaveAttribute('href', '/t/atelie-lume?periodo=90d');
		await expect.element(link('Novo orçamento')).toBeVisible();
		expect(container.querySelector('dl')).toBeNull();
	});
});
