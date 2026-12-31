import { createRawSnippet } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { Suspension } from '#lib/features/tenants/suspension.js';
import Layout from './+layout.svelte';

vi.mock('$app/state', () => ({
	page: { url: new URL('https://app.exemplo/t/atelie-lume/configuracoes') }
}));

const children = createRawSnippet(() => ({ render: () => '<p>Conteúdo da página</p>' }));

const renderLayout = (
	company = 'Ateliê Lume',
	person = 'Ana',
	suspension: Suspension | null = null
) =>
	render(Layout, {
		data: {
			me: {
				id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
				name: person,
				email: 'ana@exemplo.com',
				tenants: [{ slug: 'atelie-lume', name: company, role: 'owner', suspended: false }],
				last_tenant: 'atelie-lume'
			},
			tenant: {
				slug: 'atelie-lume',
				name: company,
				role: 'owner',
				permissions: ['tenant.update'],
				logo_updated_at: null,
				suspension
			}
		},
		params: { slug: 'atelie-lume' },
		children
	});

const switcher = () => page.getByRole('button', { name: /^Trocar de empresa/ });
const userMenu = () => page.getByRole('button', { name: /^Menu da conta de/ });

afterEach(async () => {
	await page.viewport(1280, 800);
});

describe('área da empresa', () => {
	it('tem o menu da empresa, com a página atual marcada, a troca de empresa e a conta', async () => {
		await page.viewport(1280, 800);
		await renderLayout();
		const nav = page.getByRole('navigation', { name: 'Navegação principal' });
		await expect
			.element(nav.getByRole('link', { name: 'Configurações' }))
			.toHaveAttribute('aria-current', 'page');
		await expect
			.element(nav.getByRole('link', { name: 'Início' }))
			.not.toHaveAttribute('aria-current');
		await expect.element(switcher()).toHaveTextContent('Ateliê Lume');
		await expect.element(userMenu()).toHaveTextContent('Ana');
		await expect.element(page.getByRole('main').getByText('Conteúdo da página')).toBeVisible();
	});

	it('a faixa de suspensa fica acima da página, e só quando ela está', async () => {
		const notice = page.getByRole('main').getByRole('note', { name: 'Empresa suspensa' });
		const { unmount } = await renderLayout();
		await expect.element(notice).not.toBeInTheDocument();
		await unmount();
		await renderLayout('Ateliê Lume', 'Ana', { since: '2027-01-12T15:00:00Z', reason: 'abuse' });
		await expect.element(notice).toBeVisible();
		const content = page.getByText('Conteúdo da página').element();
		expect(
			notice.element().compareDocumentPosition(content) & Node.DOCUMENT_POSITION_FOLLOWING
		).toBeTruthy();
	});

	it('a 375px, com nomes longos, ainda dá para ler a empresa e abrir os dois menus', async () => {
		await page.viewport(375, 812);
		await renderLayout(
			'Marcenaria e Reformas do Bairro Alto '.repeat(3).slice(0, 80),
			'Maria Aparecida dos Santos Albuquerque '.repeat(3).slice(0, 80)
		);
		await expect.element(switcher()).toBeInViewport({ ratio: 1 });
		await expect.element(userMenu()).toBeInViewport({ ratio: 1 });

		const company = switcher().element().getBoundingClientRect();
		const person = userMenu().element().getBoundingClientRect();
		expect(company.width).toBeGreaterThanOrEqual(120);
		expect(company.right).toBeLessThanOrEqual(person.left);
		const root = document.documentElement;
		expect(root.scrollWidth).toBeLessThanOrEqual(root.clientWidth);
	});
});
