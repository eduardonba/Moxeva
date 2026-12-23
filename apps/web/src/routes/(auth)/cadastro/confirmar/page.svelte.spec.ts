import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { completeSignupSchema } from '#lib/schemas/auth.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Page from './+page.svelte';

function renderPage(email: string | null, message?: FormMessage) {
	const form = defaults<{ name: string; password: string }, FormMessage>(
		zod4(completeSignupSchema)
	);
	form.message = message;
	return render(Page, { data: { form, email }, params: {}, form: null });
}

describe('/cadastro/confirmar', () => {
	it('mostra o e-mail confirmado só para leitura e pede uma senha nova', async () => {
		const { container } = await renderPage('ana@exemplo.com');
		const email = page.getByRole('textbox', { name: 'E-mail' });
		await expect.element(email).toHaveValue('ana@exemplo.com');
		await expect.element(email).toHaveAttribute('readonly');
		expect(container.querySelector<HTMLInputElement>('[name=password]')!.autocomplete).toBe(
			'new-password'
		);
	});

	it('senha curta explica o problema e recebe o foco', async () => {
		const { container } = await renderPage('ana@exemplo.com');
		await page.getByRole('textbox', { name: 'Seu nome' }).fill('Ana');
		await page.getByRole('button', { name: 'Mostrar senha' }).click();
		const password = page.getByRole('textbox', { name: 'Senha', exact: true });
		await password.fill('curta');
		await page.getByRole('button', { name: 'Criar conta' }).click();
		await expect
			.element(password)
			.toHaveAccessibleDescription(
				'Use 12 caracteres ou mais. Uma frase funciona bem. Use pelo menos 12 caracteres.'
			);
		await expect.element(password).toHaveFocus();
		expect(container.querySelector<HTMLInputElement>('[name=password]')!.value).toBe('curta');
	});

	it.each([
		['ao abrir', null, undefined],
		['ao enviar', 'ana@exemplo.com', { kind: 'invalid-link' }]
	] as [string, string | null, FormMessage | undefined][])(
		'link inválido %s oferece pedir outro',
		async (_, email, message) => {
			await renderPage(email, message);
			await expect
				.element(page.getByRole('heading', { level: 1 }))
				.toHaveTextContent('Este link não funciona mais');
			await expect
				.element(page.getByRole('link', { name: 'Pedir outro link' }))
				.toHaveAttribute('href', '/cadastro');
		}
	);
});
