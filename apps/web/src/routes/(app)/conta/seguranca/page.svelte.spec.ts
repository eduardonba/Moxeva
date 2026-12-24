import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { changePasswordSchema } from '#lib/schemas/auth.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Page from './+page.svelte';

const NOW = '2026-12-22T15:00:00Z';

function renderPage(result?: { sessionsError: string }) {
	return render(Page, {
		data: {
			me: {
				id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
				name: 'Ana',
				email: 'ana@exemplo.com',
				tenants: [],
				last_tenant: null
			},
			form: defaults<{ current_password: string; new_password: string }, FormMessage>(
				zod4(changePasswordSchema)
			),
			sessions: [
				{
					id: '01a29fd5-236a-75ed-9575-d0b687496ed3',
					ip: '203.0.113.10',
					user_agent: null,
					created_at: NOW,
					last_seen_at: NOW,
					current: true
				}
			],
			now: Date.parse(NOW)
		},
		params: {},
		form: result ?? null
	});
}

afterEach(() => vi.restoreAllMocks());

describe('/conta/seguranca', () => {
	it('tem uma seção para a senha e outra para os dispositivos', async () => {
		await renderPage();
		await expect.element(page.getByRole('region', { name: 'Senha' })).toBeVisible();
		await expect
			.element(page.getByRole('region', { name: 'Dispositivos conectados' }))
			.toBeVisible();
		await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
	});

	it('o gerenciador de senhas sabe a conta e distingue a senha atual da nova', async () => {
		const { container } = await renderPage();
		const inputs = container.querySelectorAll('form[action="?/senha"] input');
		const autocomplete = [...inputs].map((el) => el.getAttribute('autocomplete'));
		expect(autocomplete).toEqual(['username', 'current-password', 'new-password']);
	});

	it('senha nova curta mostra o erro no próprio campo, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderPage();
		const field = (name: string) => page.getByRole('textbox', { name, exact: true });
		await field('Senha atual').fill('uma frase bem longa');
		await field('Senha nova').fill('curta');
		await page.getByRole('button', { name: 'Trocar senha' }).click();
		await expect.element(field('Senha nova')).toHaveAttribute('aria-invalid', 'true');
		await expect.element(field('Senha nova')).toHaveFocus();
		await expect.element(field('Senha atual')).not.toHaveAttribute('aria-invalid', 'true');
		expect(send).not.toHaveBeenCalled();
	});

	it('mostra o erro ao desconectar um dispositivo', async () => {
		await renderPage({ sessionsError: 'Não foi possível desconectar. Tente de novo.' });
		await expect
			.element(page.getByRole('alert'))
			.toHaveTextContent('Não foi possível desconectar. Tente de novo.');
	});
});
