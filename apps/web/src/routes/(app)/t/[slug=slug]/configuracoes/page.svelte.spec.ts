import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { profileSchema, type ProfileData } from '#lib/schemas/profile.js';
import { tenantSchema } from '#lib/schemas/tenant.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { tenantData } from '../../../../../test/page-data.js';
import Page from './+page.svelte';

const profile = {
	legal_name: 'Lume Ltda.',
	document: '',
	email: '',
	phone: '',
	postal_code: '',
	street: '',
	number: '',
	complement: '',
	district: '',
	city: '',
	state: '',
	proposal_terms: ''
};

const SUSPENSION = { since: '2027-01-12T15:00:00Z', reason: null };

const renderPage = (audit = false, suspended = false) => {
	const base = tenantData(['tenant.update', ...(audit ? (['audit.read'] as const) : [])]);
	return render(Page, {
		data: {
			...base,
			tenant: { ...base.tenant, suspension: suspended ? SUSPENSION : null },
			nameForm: defaults<{ name: string }, FormMessage>(
				{ name: 'Ateliê Lume' },
				zod4(tenantSchema),
				{ id: 'nome' }
			),
			profileForm: defaults<ProfileData, FormMessage>(profile, zod4(profileSchema), {
				id: 'dados'
			})
		},
		params: { slug: 'atelie-lume' },
		form: null
	});
};

afterEach(() => vi.restoreAllMocks());

const name = () => page.getByRole('textbox', { name: 'Nome da empresa' });
const address = () => page.getByRole('textbox', { name: 'Endereço no site' });

describe('/t/[slug]/configuracoes', () => {
	it('suspensa, mostra os dados e nenhum formulário', async () => {
		await renderPage(true, true);
		await expect.element(page.getByText('Lume Ltda.')).toBeVisible();
		await expect.element(page.getByText('/t/atelie-lume')).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Auditoria' })).toBeVisible();
		expect(document.querySelector('form, input, textarea')).toBeNull();
	});

	it('leva à auditoria só quem pode vê-la', async () => {
		const link = page.getByRole('link', { name: 'Auditoria' });
		const { unmount } = await renderPage(true);
		await expect.element(link).toHaveAttribute('href', '/t/atelie-lume/configuracoes/auditoria');
		await unmount();
		await renderPage();
		await expect.element(name()).toBeVisible();
		expect(link.query()).toBeNull();
	});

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
		await page.getByRole('button', { name: 'Salvar', exact: true }).click();
		await expect.element(name()).toHaveAccessibleDescription('Informe o nome da empresa.');
		await expect.element(name()).toHaveFocus();
		expect(send).not.toHaveBeenCalled();
	});

	it('um formulário com erro não mexe no outro', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderPage();
		const document = page.getByRole('textbox', { name: 'CPF ou CNPJ' });
		await name().fill('Lume');
		await document.fill('11.222.333/0001-80');
		await page.getByRole('button', { name: 'Salvar dados' }).click();
		await expect
			.element(document)
			.toHaveAccessibleDescription(
				/Aparece nas suas propostas, inclusive se for um CPF\. Confira o número\./
			);
		await expect.element(document).toHaveFocus();
		await expect.element(name()).toHaveValue('Lume');
		await expect.element(name()).not.toHaveAttribute('aria-invalid');
		expect(send).not.toHaveBeenCalled();
	});

	it('sem JavaScript, cada formulário envia só os campos dele', async () => {
		const { container } = await renderPage();
		const forms = [...container.querySelectorAll('form')];
		const fields = (form: HTMLFormElement) =>
			[...new FormData(form).keys()].filter((field) => !field.startsWith('__'));
		expect(forms[1].enctype).toBe('multipart/form-data');
		expect(forms.map((form) => [form.getAttribute('action'), fields(form)])).toEqual([
			['?/nome', ['name']],
			['?/logo', ['logo']],
			['?/dados', Object.keys(profile)]
		]);
	});

	it('as condições dizem que as propostas enviadas não mudam', async () => {
		await renderPage();
		await expect
			.element(page.getByRole('textbox', { name: 'Condições padrão' }))
			.toHaveAccessibleDescription(
				'Entram em toda proposta nova, e você pode mudar em cada uma. As que já foram enviadas não mudam.'
			);
	});
});
