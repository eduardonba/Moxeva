import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { emailSchema, newPasswordSchema } from '#lib/schemas/auth.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import RequestPage from './+page.svelte';
import NewPasswordPage from './nova/+page.svelte';

describe('/recuperar-senha', () => {
	it('não confirma se a conta existe', async () => {
		const form = defaults<{ email: string }, FormMessage>(zod4(emailSchema));
		form.message = { kind: 'link-sent', email: 'ana@exemplo.com' };
		await render(RequestPage, { data: { form }, params: {}, form: null });
		await expect
			.element(page.getByText(/Se houver uma conta com este e-mail, o link chega em instantes/))
			.toBeVisible();
	});
});

describe('/recuperar-senha/nova', () => {
	const renderPage = (validLink: boolean) =>
		render(NewPasswordPage, {
			data: {
				form: defaults<{ password: string }, FormMessage>(zod4(newPasswordSchema)),
				validLink
			},
			params: {},
			form: null
		});

	it('pede só a senha nova', async () => {
		const { container } = await renderPage(true);
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Nova senha');
		const inputs = [...container.querySelectorAll('input')];
		expect(inputs.map(({ name, autocomplete }) => [name, autocomplete])).toEqual([
			['password', 'new-password']
		]);
	});

	it('link inválido oferece pedir outro', async () => {
		await renderPage(false);
		await expect
			.element(page.getByRole('link', { name: 'Pedir outro link' }))
			.toHaveAttribute('href', '/recuperar-senha');
	});
});
