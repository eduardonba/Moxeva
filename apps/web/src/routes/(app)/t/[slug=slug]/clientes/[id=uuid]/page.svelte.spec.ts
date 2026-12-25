import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { Customer } from '#lib/features/customers/customer.js';
import { contactSchema, type ContactData } from '#lib/schemas/customer.js';
import { CONFIRMED } from '#lib/utils/action.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { tenantData } from '../../../../../../test/page-data.js';
import Page from './+page.svelte';

const ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';
const NOTHING = {
	postal_code: null,
	street: null,
	number: null,
	complement: null,
	district: null,
	city: null,
	state: null
};
const customer: Customer = {
	id: ID,
	kind: 'company',
	name: 'Ótica Central',
	document: '11222333000181',
	email: null,
	phone: '(11) 3333-4444',
	address: { ...NOTHING, city: 'Natal', state: 'RN' },
	notes: 'Paga em dia.\nLigar à tarde.',
	revision: 1,
	archived: false,
	contacts: [],
	created_at: '2026-12-24T12:00:00Z',
	updated_at: '2026-12-24T12:00:00Z'
};

const show = (changes: Partial<Customer> = {}, canWrite = true, result: object | null = null) =>
	render(Page, {
		data: {
			...tenantData(canWrite ? ['customers.write'] : []),
			customer: { ...customer, ...changes },
			contactForms: [],
			newContact: defaults<ContactData, FormMessage>(zod4(contactSchema), { id: 'novo-contato' })
		},
		params: { slug: 'atelie-lume', id: ID },
		form: result as never
	});
const button = (name: string) => page.getByRole('button', { name, exact: true });

describe('/t/[slug]/clientes/[id]', () => {
	it('mostra só o que foi preenchido', async () => {
		const { container } = await show();
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Ótica Central');
		expect(document.title).toBe('Ateliê Lume: Ótica Central — Moxeva');
		const labels = [...container.querySelectorAll('dt')].map((term) => term.textContent.trim());
		expect(labels).toEqual(['Tipo', 'CNPJ', 'Telefone', 'Endereço', 'Observações']);
		await expect.element(page.getByText('11.222.333/0001-81')).toBeVisible();
		await expect.element(page.getByText('Natal - RN')).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: '(11) 3333-4444' }))
			.toHaveAttribute('href', 'tel:1133334444');
	});

	it('quem pode mudar edita, arquiva e exclui', async () => {
		await show();
		await expect
			.element(page.getByRole('link', { name: 'Editar' }))
			.toHaveAttribute('href', `/t/atelie-lume/clientes/${ID}/editar`);
		await expect.element(button('Arquivar')).toBeVisible();
		expect(button('Desarquivar').query()).toBeNull();
		await button('Excluir').click();
		const dialog = page.getByRole('dialog', { name: 'Excluir Ótica Central?' });
		await expect.element(dialog).toMatchTextContent(/contatos/);
		await expect.element(dialog).toMatchTextContent(/arquive/);
	});

	// O botão enviado antes de o JavaScript carregar não passou pela janela que pergunta.
	it('excluir sem ter confirmado: a página pergunta, e desistir volta ao cliente', async () => {
		await show({}, true, { place: 'cliente', confirming: true });
		const question = page.getByRole('alert');
		await expect.element(question).toMatchTextContent(/Excluir Ótica Central\?/);
		await expect.element(question).toMatchTextContent(/contatos/);
		const confirm = question.getByRole('button', { name: 'Excluir cliente' }).element();
		const form = confirm.closest('form')!;
		expect(form.getAttribute('action')).toBe('?/excluir');
		expect(Object.fromEntries(new FormData(form))).toEqual(CONFIRMED);
		await expect
			.element(question.getByRole('link', { name: 'Cancelar' }))
			.toHaveAttribute('href', `/t/atelie-lume/clientes/${ID}`);
	});

	it('arquivado: diz isso e oferece desarquivar', async () => {
		await show({ archived: true });
		await expect.element(page.getByText('Arquivado', { exact: true })).toBeVisible();
		await expect.element(button('Desarquivar')).toBeVisible();
		expect(button('Arquivar').query()).toBeNull();
	});

	it('quem só lê não vê nenhuma ação', async () => {
		const { container } = await show({}, false);
		await expect.element(page.getByRole('heading', { level: 1 })).toBeVisible();
		expect(container.querySelector('form, button, details')).toBeNull();
		expect(page.getByRole('link', { name: 'Editar' }).query()).toBeNull();
	});

	it('uma recusa aparece na parte da página em que a pessoa mexeu', async () => {
		const notice = { kind: 'error', text: 'Sem permissão' };
		await show({}, true, { place: 'contatos', notice });
		const contacts = page.getByRole('region', { name: 'Contatos' });
		await expect.element(contacts.getByRole('alert')).toHaveTextContent('Sem permissão');
		expect(page.getByRole('alert').elements()).toHaveLength(1);
	});

	it('cabe em 375 px com um nome de 120 letras', async () => {
		await page.viewport(375, 800);
		const long = 'W'.repeat(120);
		const { container } = await show({ name: long, notes: long, email: `${long}@x.com` });
		await expect.element(button('Excluir')).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
