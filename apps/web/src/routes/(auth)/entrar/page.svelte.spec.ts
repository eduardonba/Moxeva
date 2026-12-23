import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { loginSchema } from '#lib/schemas/auth.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Page from './+page.svelte';

function renderPage(options: { message?: FormMessage; passwordChanged?: boolean } = {}) {
	const form = defaults<{ email: string; password: string }, FormMessage>(zod4(loginSchema));
	form.message = options.message;
	return render(Page, {
		data: { form, passwordChanged: options.passwordChanged ?? false },
		params: {},
		form: null
	});
}

afterEach(() => vi.restoreAllMocks());

const password = () => page.getByRole('textbox', { name: 'Senha', exact: true });

describe('/entrar', () => {
	it('tem um título e campos que o gerenciador de senhas reconhece', async () => {
		const { container } = await renderPage();
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Entrar');
		expect(document.title).toBe('Entrar — Moxeva');
		const autocomplete = [...container.querySelectorAll('input')].map((el) => el.autocomplete);
		expect(autocomplete).toEqual(['username', 'current-password']);
	});

	it('mostra o erro geral como alerta', async () => {
		await renderPage({ message: { kind: 'error', text: 'E-mail ou senha incorretos.' } });
		await expect.element(page.getByRole('alert')).toHaveTextContent('E-mail ou senha incorretos.');
	});

	it('confirma a troca de senha', async () => {
		await renderPage({ passwordChanged: true });
		await expect.element(page.getByText('Senha alterada. Entre com a nova senha.')).toBeVisible();
	});

	it('campo vazio mostra o erro no próprio campo, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		const { container } = await renderPage({
			message: { kind: 'error', text: 'E-mail ou senha incorretos.' }
		});
		await page.getByRole('button', { name: 'Entrar' }).click();
		const email = page.getByRole('textbox', { name: 'E-mail' });
		await expect.element(email).toHaveAccessibleDescription('Informe seu e-mail.');
		await expect.element(email).toHaveFocus();
		await page.getByRole('button', { name: 'Mostrar senha' }).click();
		await expect.element(password()).toHaveAccessibleDescription('Informe sua senha.');
		expect(container.querySelectorAll('[aria-invalid="true"]')).toHaveLength(2);
		// O aviso da tentativa anterior sairia de contexto.
		await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
		expect(send).not.toHaveBeenCalled();
	});
});
