import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { contactSchema, type ContactData } from '#lib/schemas/customer.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import ContactList from './ContactList.svelte';
import { toContactForm } from './customer.js';

const zeca = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed4',
	name: 'Zeca',
	role: 'Compras',
	email: 'zeca@x.com',
	phone: '(11) 3333-4444 ramal 12'
};
const lia = { ...zeca, id: '01a29fd5-236a-75ed-9575-d0b687496ed5', name: 'Lia', role: null };

const formOf = (contact?: typeof zeca | typeof lia) => {
	const form = defaults<ContactData, FormMessage>(zod4(contactSchema), {
		id: contact?.id ?? 'novo-contato'
	});
	if (contact) form.data = toContactForm(contact);
	return form;
};
const show = (contacts: (typeof zeca | typeof lia)[] = [zeca, lia], canWrite = true) =>
	render(ContactList, {
		contacts,
		forms: canWrite ? contacts.map(formOf) : [],
		newForm: formOf(),
		canWrite
	});
const edit = (name: string) => page.getByText(`Editar ${name}`);
const add = () => page.getByText('Adicionar contato');

afterEach(() => vi.restoreAllMocks());

describe('ContactList', () => {
	it('e-mail e telefone são links, e o ramal não entra no número', async () => {
		await show([zeca]);
		await expect
			.element(page.getByRole('link', { name: 'zeca@x.com' }))
			.toHaveAttribute('href', 'mailto:zeca@x.com');
		await expect
			.element(page.getByRole('link', { name: zeca.phone }))
			.toHaveAttribute('href', 'tel:1133334444');
	});

	it('o e-mail digitado também como telefone não quebra a lista', async () => {
		const email = '11987654321@x.com';
		await show([{ ...zeca, email, phone: email }]);
		await expect.element(page.getByRole('link', { name: email }).nth(1)).toBeVisible();
	});

	// Um embaixo do outro: baixos demais, o dedo liga em vez de escrever.
	it('os links têm altura para tocar', async () => {
		await show([zeca]);
		await expect.element(page.getByRole('link').nth(1)).toBeVisible();
		for (const link of page.getByRole('link').elements()) {
			expect(link.getBoundingClientRect().height).toBeGreaterThanOrEqual(24);
		}
	});

	it('quem só lê não vê nada para mudar', async () => {
		const { container } = await show([zeca], false);
		await expect.element(page.getByText('Zeca')).toBeVisible();
		expect(container.querySelector('form, details, button')).toBeNull();
	});

	it('o erro de um contato não aparece no outro', async () => {
		const send = vi.spyOn(window, 'fetch');
		await show();
		await edit('Zeca').click();
		await edit('Lia').click();
		const names = page.getByRole('textbox', { name: 'Nome' });
		await names.nth(0).fill('');
		await page.getByRole('button', { name: 'Salvar' }).nth(0).click();
		await expect.element(names.nth(0)).toHaveAttribute('aria-invalid', 'true');
		await expect.element(names.nth(1)).not.toHaveAttribute('aria-invalid', 'true');
		expect(page.getByText('Informe o nome.').elements()).toHaveLength(1);
		expect(send).not.toHaveBeenCalled();
	});

	// Enviado sem JavaScript, a página volta pronta: fechado, ninguém veria o motivo.
	it('abre sozinho o contato que voltou com erro', async () => {
		const refused = formOf(zeca);
		refused.valid = false;
		refused.errors = { name: ['Informe o nome.'] };
		await render(ContactList, {
			contacts: [zeca, lia],
			forms: [refused, formOf(lia)],
			newForm: formOf(),
			canWrite: true
		});
		await expect.element(page.getByText('Informe o nome.')).toBeVisible();
		expect(document.querySelectorAll('details[open]')).toHaveLength(1);
	});

	it('fechado, acompanha o que outra pessoa salvou; aberto, não perde o que foi digitado', async () => {
		const { rerender } = await show([zeca, lia]);
		await edit('Zeca').click();
		await page.getByRole('textbox', { name: 'Cargo' }).fill('Financeiro');
		const saved = [
			{ ...zeca, role: 'Vendas' },
			{ ...lia, role: 'Direção' }
		];
		await rerender({ contacts: saved, forms: saved.map(formOf) });
		await edit('Lia').click();
		const roles = page.getByRole('textbox', { name: 'Cargo' });
		await expect.element(roles.nth(0)).toHaveValue('Financeiro');
		await expect.element(roles.nth(1)).toHaveValue('Direção');
	});

	it('remover pergunta antes e diz quem sai', async () => {
		await show([zeca]);
		await edit('Zeca').click();
		await page.getByRole('button', { name: 'Remover Zeca' }).click();
		await expect.element(page.getByRole('dialog', { name: 'Remover Zeca?' })).toBeVisible();
	});

	it('com 10 contatos, adicionar dá lugar a uma explicação', async () => {
		const many = Array.from({ length: 10 }, (_, index) => ({
			...zeca,
			id: `01a29fd5-236a-75ed-9575-d0b68749600${index}`
		}));
		await show(many);
		await expect.element(page.getByText(/já tem 10 contatos/)).toBeVisible();
		expect(add().query()).toBeNull();
	});

	it('sem contatos, diz isso e oferece adicionar', async () => {
		await show([]);
		await expect.element(page.getByText('Nenhum contato cadastrado.')).toBeVisible();
		await add().click();
		await expect.element(page.getByRole('button', { name: 'Adicionar' })).toBeVisible();
	});

	it('nomes e contatos longos cabem em 375 px', async () => {
		await page.viewport(375, 800);
		const long = {
			...zeca,
			name: 'W'.repeat(120),
			role: 'W'.repeat(80),
			email: `${'w'.repeat(60)}@${'x'.repeat(60)}.com`
		};
		const { container } = await show([long]);
		await expect.element(page.getByRole('listitem')).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
