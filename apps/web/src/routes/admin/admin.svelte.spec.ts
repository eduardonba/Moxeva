import { createRawSnippet } from 'svelte';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { PLANS } from '#lib/features/billing/plan.fixture.js';
import {
	ADMIN,
	entryWith,
	pageOf,
	SUSPENDED,
	tenantWith
} from '#lib/features/platform/platform.fixture.js';
import type { PlatformTenant } from '#lib/features/platform/platform.js';
import { suspensionSchema, type SuspensionData } from '#lib/schemas/suspension.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Layout from './+layout.svelte';
import List from './+page.svelte';
import Tenant from './empresas/[slug=slug]/+page.svelte';
import Records from './registros/+page.svelte';

const NO_FILTER = { q: '', kind: undefined, archived: false, page: 1 };
const link = (name: string) => page.getByRole('link', { name, exact: true });
const button = (name: string) => page.getByRole('button', { name, exact: true });

describe('layout', () => {
	const show = (open = true) =>
		render(Layout, {
			data: { admin: { ...ADMIN, open } },
			params: {},
			children: createRawSnippet(() => ({ render: () => '<a href="/admin/empresas/x">X</a>' }))
		} as never);

	it('nenhum link carrega antes do clique', async () => {
		document.body.dataset.sveltekitPreloadData = 'hover';
		await show();
		const links = page.getByRole('link').elements();
		expect(links).toHaveLength(3);
		for (const item of links) {
			const nearest = item.closest<HTMLElement>('[data-sveltekit-preload-data]')!;
			expect(nearest.dataset.sveltekitPreloadData).toBe('false');
		}
		delete document.body.dataset.sveltekitPreloadData;
	});

	it('sair da administração não é sair da conta', async () => {
		await show();
		const form = button('Sair da administração').element().closest('form')!;
		expect(form.getAttribute('action')).toBe('/admin/entrar?/sair');
		expect(form.method).toBe('post');
	});

	it('sem a senha, só o cabeçalho', async () => {
		await show(false);
		await expect.element(page.getByText('Administração do Moxeva')).toBeVisible();
		await expect.element(page.getByRole('navigation')).not.toBeInTheDocument();
		await expect.element(button('Sair da administração')).not.toBeInTheDocument();
	});
});

describe('/admin', () => {
	const show = (tenants: PlatformTenant[], query: object = NO_FILTER) =>
		render(List, {
			data: { admin: ADMIN, plans: PLANS, tenants: pageOf(tenants), query },
			params: {},
			form: null
		} as never);

	it('mostra o endereço, o plano, o uso e a situação de cada empresa', async () => {
		await show([
			tenantWith({ usage: { members: 3, customers: 50, proposals: 2 } }),
			{ ...SUSPENDED, slug: 'oficina-beta', name: 'Oficina Beta' }
		]);
		await expect
			.element(link('Ateliê Lume'))
			.toHaveAttribute('href', '/admin/empresas/atelie-lume');
		const [first, second] = page.getByRole('row').elements().slice(1);
		expect(first.textContent).toMatch(/atelie-lume/);
		expect(first.textContent).toMatch(/01\/12\/2026/);
		expect(first.textContent).toMatch(/3 de 2\s+pessoas,\s+acima do limite/);
		// No limite não é acima dele.
		expect(first.textContent).not.toMatch(/50 de 50\s+clientes,/);
		expect(first.textContent).toMatch(/Em uso/);
		expect(second.textContent).toMatch(/Suspensa/);
	});

	it('vazia, e com filtro sem resultado', async () => {
		const { unmount } = await show([]);
		await expect.element(page.getByText('Nenhuma empresa ainda')).toBeVisible();
		await unmount();
		await show([], { ...NO_FILTER, q: 'zzz' });
		await expect.element(page.getByText('Nada corresponde a “zzz”.')).toBeVisible();
		await expect.element(link('Limpar a busca')).toHaveAttribute('href', '/admin');
	});
});

describe('/admin/empresas/[slug]', () => {
	const show = async (tenant: PlatformTenant, address = '') =>
		render(Tenant, {
			data: {
				admin: ADMIN,
				plans: PLANS,
				tenant,
				suspensionForm: await superValidate<SuspensionData, FormMessage>(
					{ reason: tenant.suspension?.reason ?? '', address },
					zod4(suspensionSchema(tenant.slug)),
					{ errors: false }
				)
			},
			params: { slug: tenant.slug },
			form: null
		} as never);

	it('mostra os Donos, o uso, o plano e o que acontece ao suspender', async () => {
		await show(
			tenantWith({ next_plan: { plan: 'professional', name: 'Profissional', on: '2027-02-01' } })
		);
		await expect.element(page.getByText('ana@exemplo.com')).toBeVisible();
		await expect.element(page.getByText('3 de 50 clientes ativos')).toBeVisible();
		await expect.element(page.getByText(/troca para o Profissional em 01\/02\/2027/)).toBeVisible();
		await expect.element(page.getByLabelText('Plano novo')).toHaveValue('free');
		await expect.element(page.getByText(/O cliente não fica sabendo/)).toBeVisible();
		await expect.element(button('Reativar empresa')).not.toBeInTheDocument();
	});

	it('sem motivo e com outro endereço, diz o que falta', async () => {
		await show(tenantWith());
		await page.getByLabelText('Endereço da empresa').fill('outra');
		await button('Suspender empresa').click();
		await expect.element(page.getByText('Escolha o motivo.', { exact: true })).toBeVisible();
		await expect.element(page.getByText('Digite atelie-lume.', { exact: true })).toBeVisible();
		await expect.element(page.getByLabelText('Endereço da empresa')).toBeInvalid();
	});

	it('suspensa: desde quando, por quê, e como desfazer', async () => {
		await show(SUSPENDED);
		await expect.element(page.getByText('Suspensa desde 12/01/2027')).toBeVisible();
		await expect.element(page.getByText('Motivo: pedido judicial.')).toBeVisible();
		await expect.element(button('Reativar empresa')).toBeVisible();
		await expect.element(button('Mudar o motivo')).toBeVisible();
		await expect.element(page.getByLabelText('Motivo')).toHaveValue('court_order');
		await expect.element(button('Suspender empresa')).not.toBeInTheDocument();
	});
});

describe('/admin/registros', () => {
	const show = (audit: object) =>
		render(Records, { data: { admin: ADMIN, audit }, params: {}, form: null } as never);

	it('quem, o quê, em qual empresa e quando', async () => {
		const tenant = { slug: 'atelie-lume', name: 'Ateliê Lume' };
		await show(
			pageOf(
				[
					entryWith({ action: 'platform.tenant_viewed', tenant }),
					entryWith({ action: 'platform.admin_granted', by: null, person: 'Rui' })
				],
				{ total: 30 }
			)
		);
		const [first, second] = page.getByRole('listitem').elements();
		expect(first.textContent.replace(/\s+/g, ' ')).toContain(
			'Rui abriu a página da empresa: Ateliê Lume (atelie-lume)'
		);
		expect(second.textContent.replace(/\s+/g, ' ')).toContain(
			'Comando no servidor deu o acesso de administração a Rui'
		);
		await expect.element(link('Página 2')).toHaveAttribute('href', '/admin/registros?pagina=2');
	});

	it('vazia', async () => {
		await show(pageOf([]));
		await expect.element(page.getByText('Nada aconteceu ainda')).toBeVisible();
	});
});
