import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { tenantSchema } from '#lib/schemas/tenant.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Page from './+page.svelte';

const renderPage = () =>
	render(Page, {
		data: {
			me: {
				id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
				name: 'Ana',
				email: 'ana@exemplo.com',
				tenants: [],
				last_tenant: 'atelie-lume'
			},
			tenant: {
				slug: 'atelie-lume',
				name: 'Ateliê Lume',
				role: 'owner',
				permissions: ['tenant.update']
			},
			form: defaults<{ name: string }, FormMessage>({ name: 'Ateliê Lume' }, zod4(tenantSchema))
		},
		params: { slug: 'atelie-lume' },
		form: null
	});

afterEach(() => vi.restoreAllMocks());

const name = () => page.getByRole('textbox', { name: 'Nome da empresa' });
const address = () => page.getByRole('textbox', { name: 'Endereço' });

describe('/t/[slug]/configuracoes', () => {
	it('mostra o nome atual, e o endereço só para leitura', async () => {
		await renderPage();
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Configurações');
		// Com duas empresas abertas, o título diz de qual é cada aba.
		expect(document.title).toBe('Ateliê Lume: configurações — Moxeva');
		await expect.element(name()).toHaveValue('Ateliê Lume');
		await expect.element(address()).toHaveValue('/t/atelie-lume');
		await expect.element(address()).toHaveAttribute('readonly');
		await expect.element(address()).not.toHaveAttribute('name');
		await expect
			.element(address())
			.toHaveAccessibleDescription(
				'O endereço não muda, para os links antigos continuarem funcionando.'
			);
	});

	it('nome vazio mostra o erro no campo, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderPage();
		await name().fill('  ');
		await page.getByRole('button', { name: 'Salvar' }).click();
		await expect.element(name()).toHaveAccessibleDescription('Informe o nome da empresa.');
		await expect.element(name()).toHaveFocus();
		expect(send).not.toHaveBeenCalled();
	});
});
