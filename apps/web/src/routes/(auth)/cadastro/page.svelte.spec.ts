import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { emailSchema } from '#lib/schemas/auth.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Page from './+page.svelte';

function renderPage(message?: FormMessage) {
	const form = defaults<{ email: string }, FormMessage>(zod4(emailSchema));
	form.message = message;
	return render(Page, { data: { form }, params: {}, form: null });
}

afterEach(() => vi.restoreAllMocks());

describe('/cadastro', () => {
	it('pede só o e-mail', async () => {
		const { container } = await renderPage();
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Criar conta');
		expect(document.title).toBe('Criar conta — Moxeva');
		expect([...container.querySelectorAll('input')].map((el) => el.name)).toEqual(['email']);
	});

	it('e-mail inválido mostra o erro no campo, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderPage();
		const email = page.getByRole('textbox', { name: 'E-mail' });
		await email.fill('ana');
		await page.getByRole('button', { name: 'Continuar' }).click();
		await expect.element(email).toHaveAccessibleDescription('Informe um e-mail válido.');
		await expect.element(email).toHaveFocus();
		expect(send).not.toHaveBeenCalled();
	});

	it('depois do envio mostra o endereço e deixa usar outro', async () => {
		await renderPage({ kind: 'link-sent', email: 'ana@exemplo.com' });
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Confira seu e-mail');
		await expect.element(page.getByText('ana@exemplo.com')).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Usar outro e-mail' }))
			.toHaveAttribute('href', '/cadastro');
	});
});
