import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { completeSignupSchema } from '#lib/schemas/auth.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { tabDraft } from '#lib/utils/tab-draft.js';
import Page from './+page.svelte';

const TOKEN = 'b2'.repeat(32);
const mocks = vi.hoisted(() => ({ page: { url: new URL('https://app.exemplo/convite') } }));
vi.mock('$app/state', () => mocks);

const INVITATION = {
	tenant: 'Ateliê Lume',
	invited_by: 'Ana Lima',
	role: 'sales' as const,
	email: 'bia@exemplo.com',
	has_account: false
};

interface Options {
	invitation?: Partial<typeof INVITATION> | null;
	account?: { email: string; invited: boolean } | null;
	message?: FormMessage;
	result?: { invalidLink: true } | { acceptError: string } | null;
}

function renderPage({ invitation = {}, account = null, message, result = null }: Options = {}) {
	const form = defaults<{ name: string; password: string }, FormMessage>(
		zod4(completeSignupSchema)
	);
	form.message = message;
	return render(Page, {
		data: { form, account, invitation: invitation && { ...INVITATION, ...invitation } },
		params: {},
		form: result as never
	});
}

const heading = () => page.getByRole('heading', { level: 1 });
const loginHref = `/entrar?voltar=${encodeURIComponent(`/convite?token=${TOKEN}`)}`;

beforeEach(() => {
	mocks.page.url = new URL(`https://app.exemplo/convite?token=${TOKEN}`);
});
afterEach(() => vi.restoreAllMocks());

describe('/convite', () => {
	it('sem conta: diz quem convidou e pede só nome e senha', async () => {
		const { container } = await renderPage();
		await expect.element(heading()).toHaveTextContent('Entrar em Ateliê Lume');
		await expect
			.element(page.getByText('Ana Lima convidou você, com a função Vendas.'))
			.toBeVisible();
		const email = page.getByRole('textbox', { name: 'E-mail' });
		await expect.element(email).toHaveValue('bia@exemplo.com');
		await expect.element(email).toHaveAttribute('readonly');
		await expect.element(email).not.toHaveAttribute('name');
		await expect.element(page.getByRole('textbox', { name: 'Seu nome' })).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Criar conta e entrar' })).toBeVisible();
		// Uma action com nome troca o endereço inteiro: sem o link nela, ele se perderia.
		expect(container.querySelector('form')!.getAttribute('action')).toBe(
			`?/criar-conta&token=${TOKEN}`
		);
	});

	it('senha curta mostra o erro no campo, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderPage();
		await page.getByRole('textbox', { name: 'Seu nome' }).fill('Bia');
		await page.getByRole('button', { name: 'Mostrar senha' }).click();
		await page.getByRole('textbox', { name: 'Senha', exact: true }).fill('curta');
		await page.getByRole('button', { name: 'Criar conta e entrar' }).click();
		await expect.element(page.getByText('Use pelo menos 12 caracteres.')).toBeVisible();
		expect(send).not.toHaveBeenCalled();
	});

	it('com conta e sem sessão: pede para entrar e volta para cá', async () => {
		await renderPage({ invitation: { has_account: true } });
		await expect.element(heading()).toHaveTextContent('Entrar em Ateliê Lume');
		await expect.element(page.getByText('bia@exemplo.com')).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Entrar para aceitar' }))
			.toHaveAttribute('href', loginHref);
		expect(page.getByRole('textbox').query()).toBeNull();
	});

	it('com a conta convidada aberta: basta aceitar', async () => {
		const { container } = await renderPage({
			invitation: { has_account: true },
			account: { email: 'bia@exemplo.com', invited: true }
		});
		await expect.element(page.getByRole('button', { name: 'Aceitar convite' })).toBeVisible();
		expect(container.querySelector('form')!.getAttribute('action')).toBe(
			`?/aceitar&token=${TOKEN}`
		);
	});

	it.each([true, false])(
		'com outra conta aberta: mostra os dois e-mails e oferece sair (convidado com conta: %s)',
		async (has_account) => {
			const { container } = await renderPage({
				invitation: { has_account },
				account: { email: 'caio@exemplo.com', invited: false }
			});
			await expect.element(page.getByText('bia@exemplo.com')).toBeVisible();
			await expect.element(page.getByText('caio@exemplo.com')).toBeVisible();
			await expect
				.element(page.getByRole('button', { name: 'Sair e usar o e-mail convidado' }))
				.toBeVisible();
			const form = container.querySelector('form')!;
			expect(form.getAttribute('action')).toBe('/sair');
			expect(new FormData(form).get('voltar')).toBe(`/convite?token=${TOKEN}`);
			expect(page.getByRole('button', { name: 'Aceitar convite' }).query()).toBeNull();
		}
	);

	it('sair por aqui também apaga o que ficou por salvar nesta aba', async () => {
		tabDraft('orcamento:1', 'caio@exemplo.com').write('x');
		const { container } = await renderPage({
			account: { email: 'caio@exemplo.com', invited: false }
		});
		container.addEventListener('submit', (event) => event.preventDefault());
		await page.getByRole('button', { name: 'Sair e usar o e-mail convidado' }).click();
		expect(sessionStorage).toHaveLength(0);
	});

	it.each([
		['ao abrir', { invitation: null }],
		['ao aceitar', { result: { invalidLink: true } }],
		['ao criar a conta', { message: { kind: 'invalid-link' } }]
	] as [string, Options][])('link que não vale %s', async (_, options) => {
		await renderPage(options);
		await expect.element(heading()).toHaveTextContent('Este link não funciona mais');
		await expect
			.element(page.getByText('Se você já aceitou o convite, a empresa está na sua lista.'))
			.toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Entrar' }))
			.toHaveAttribute('href', '/entrar');
	});

	// Quem perdeu a resposta do aceite abre o link de novo e precisa achar a empresa.
	it('link que não vale, com sessão, leva às empresas', async () => {
		await renderPage({ invitation: null, account: { email: 'bia@exemplo.com', invited: false } });
		await expect
			.element(page.getByRole('link', { name: 'Ver suas empresas' }))
			.toHaveAttribute('href', '/empresas');
	});

	it('uma recusa ao aceitar aparece na página', async () => {
		await renderPage({
			account: { email: 'bia@exemplo.com', invited: true },
			result: { acceptError: 'Este convite é para outro e-mail.' }
		});
		await expect
			.element(page.getByRole('alert'))
			.toHaveTextContent('Este convite é para outro e-mail.');
	});

	it('um nome de empresa enorme cabe no cartão em 375 px', async () => {
		await page.viewport(375, 800);
		await renderPage({ invitation: { tenant: 'L'.repeat(80), invited_by: 'A'.repeat(80) } });
		await expect.element(heading()).toBeVisible();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(375);
	});
});
