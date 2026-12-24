import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Page from './+page.svelte';

const me = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	name: 'Ana',
	email: 'ana@exemplo.com',
	tenants: [],
	last_tenant: 'atelie-lume'
};

const renderPage = () =>
	render(Page, {
		data: {
			me,
			tenant: {
				slug: 'atelie-lume',
				name: 'Ateliê Lume',
				role: 'owner',
				permissions: ['tenant.update']
			}
		},
		params: { slug: 'atelie-lume' }
	});

const settings = () => page.getByRole('link', { name: 'Ver configurações' });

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

	it('leva às configurações só quem pode alterá-las', async () => {
		const { rerender } = await renderPage();
		await expect.element(settings()).toHaveAttribute('href', '/t/atelie-lume/configuracoes');
		await rerender({
			data: {
				me,
				tenant: {
					slug: 'atelie-lume',
					name: 'Ateliê Lume',
					role: 'viewer',
					permissions: []
				}
			}
		});
		await expect.element(settings()).not.toBeInTheDocument();
	});
});
