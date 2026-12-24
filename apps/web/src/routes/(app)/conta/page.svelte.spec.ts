import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { nameSchema } from '#lib/schemas/auth.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Page from './+page.svelte';

const me = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	name: 'Ana',
	email: 'ana@exemplo.com',
	tenants: [],
	last_tenant: null
};

const renderPage = () =>
	render(Page, {
		data: {
			me,
			form: defaults<{ name: string }, FormMessage>({ name: me.name }, zod4(nameSchema))
		},
		params: {},
		form: null
	});

afterEach(() => vi.restoreAllMocks());

describe('/conta', () => {
	it('mostra os dados da pessoa e não deixa editar o e-mail', async () => {
		await renderPage();
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Minha conta');
		await expect.element(page.getByRole('textbox', { name: 'Nome' })).toHaveValue('Ana');
		const email = page.getByRole('textbox', { name: 'E-mail' });
		await expect.element(email).toHaveValue('ana@exemplo.com');
		await expect.element(email).toHaveAttribute('readonly');
		await expect.element(email).not.toHaveAttribute('name');
	});

	it('nome vazio mostra o erro no campo, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderPage();
		const name = page.getByRole('textbox', { name: 'Nome' });
		await name.fill('   ');
		await page.getByRole('button', { name: 'Salvar' }).click();
		await expect.element(name).toHaveAccessibleDescription('Informe seu nome.');
		await expect.element(name).toHaveFocus();
		expect(send).not.toHaveBeenCalled();

		await name.fill('Bia');
		await expect.element(name).not.toHaveAttribute('aria-invalid');
	});
});
