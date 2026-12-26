import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { tenantData } from '../../../../test/page-data.js';
import Page from './+page.svelte';

const renderPage = (
	permissions: ('members.manage' | 'customers.write' | 'budgets.write')[] = ['members.manage']
) => render(Page, { data: tenantData(permissions), params: { slug: 'atelie-lume' } });

const invite = () => page.getByRole('link', { name: 'Convidar pessoas' });
const addCustomer = () => page.getByRole('link', { name: 'Cadastrar cliente' });

describe('início da empresa', () => {
	it('saúda a pessoa e diz em que empresa ela está e com qual função', async () => {
		await renderPage();
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Olá, Ana');
		await expect.element(page.getByText('Ateliê Lume · Dono')).toBeVisible();
	});

	it('não inventa números nem gráficos enquanto não há dados', async () => {
		const { container } = await renderPage();
		await expect.element(page.getByText('Sua empresa está pronta')).toBeVisible();
		expect(container.textContent).not.toMatch(/\d/);
		// O ícone decorativo é oculto; um gráfico teria nome.
		const figures = 'table, canvas, [role="img"]:not([aria-hidden="true"])';
		expect(container.querySelector(figures)).toBeNull();
	});

	it('oferece cadastrar um cliente só a quem pode', async () => {
		const { rerender } = await renderPage(['customers.write']);
		await expect.element(addCustomer()).toHaveAttribute('href', '/t/atelie-lume/clientes/novo');
		expect(invite().query()).toBeNull();
		await rerender({ data: tenantData([]) });
		await expect.element(addCustomer()).not.toBeInTheDocument();
	});

	it('oferece começar um orçamento só a quem pode', async () => {
		const { rerender } = await renderPage(['budgets.write']);
		const add = page.getByRole('link', { name: 'Novo orçamento' });
		await expect.element(add).toHaveAttribute('href', '/t/atelie-lume/orcamentos/novo');
		await rerender({ data: tenantData([]) });
		await expect.element(add).not.toBeInTheDocument();
	});

	it('oferece convidar pessoas só a quem pode', async () => {
		const { rerender } = await renderPage();
		await expect.element(invite()).toHaveAttribute('href', '/t/atelie-lume/membros');
		await rerender({ data: tenantData([]) });
		await expect.element(invite()).not.toBeInTheDocument();
	});
});
