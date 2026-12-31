import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { tenantSchema } from '#lib/schemas/tenant.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import Page from './+page.svelte';

const me = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	name: 'Ana',
	email: 'ana@exemplo.com',
	tenants: [],
	last_tenant: null
};

const TENANTS = [
	{ slug: 'atelie-lume', name: 'Ateliê Lume', role: 'owner' as const, suspended: false },
	{ slug: 'oficina-beta', name: 'Oficina Beta', role: 'viewer' as const, suspended: false }
];

function renderPage(name = '', message?: FormMessage, tenants: typeof TENANTS = []) {
	const form = defaults<{ name: string }, FormMessage>({ name }, zod4(tenantSchema));
	form.message = message;
	return render(Page, { data: { me: { ...me, tenants }, form }, params: {}, form: null });
}

afterEach(() => vi.restoreAllMocks());

const field = () => page.getByRole('textbox', { name: 'Nome da empresa' });
const submit = () => page.getByRole('button', { name: 'Criar empresa' });

describe('/empresas/nova', () => {
	it('pede só o nome, que o navegador sabe preencher', async () => {
		await renderPage();
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Criar empresa');
		await expect.element(field()).toHaveAttribute('autocomplete', 'organization');
		expect(page.getByRole('textbox').elements()).toHaveLength(1);
	});

	it('nome vazio mostra o erro no campo, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderPage();
		await submit().click();
		await expect.element(field()).toHaveAccessibleDescription(/Informe o nome da empresa\.$/);
		await expect.element(field()).toHaveFocus();
		expect(send).not.toHaveBeenCalled();
	});

	it('uma recusa aparece no topo e o nome digitado continua no campo', async () => {
		const text = 'Você já é Dono de 5 empresas, o máximo por enquanto.';
		await renderPage('Sexta empresa', { kind: 'error', text });
		await expect.element(page.getByRole('alert')).toHaveTextContent(text);
		await expect.element(field()).toHaveValue('Sexta empresa');
	});

	it('durante o envio o botão espera, para não criar duas', async () => {
		vi.spyOn(window, 'fetch').mockReturnValue(new Promise(() => undefined));
		await renderPage();
		await field().fill('Ateliê Lume');
		await submit().click();
		await expect.element(submit()).toHaveAttribute('aria-busy', 'true');
		await expect.element(submit()).toBeDisabled();
	});

	// A conexão pode cair depois de a empresa nascer: quem volta para cá precisa vê-la.
	it('mostra as empresas que a pessoa já tem, com link para cada uma', async () => {
		await renderPage('', undefined, TENANTS);
		const list = page.getByRole('list', { name: 'Você já participa de' });
		await expect
			.element(list.getByRole('link', { name: 'Ateliê Lume' }))
			.toHaveAttribute('href', '/t/atelie-lume');
		await expect
			.element(list.getByRole('link', { name: 'Oficina Beta' }))
			.toHaveAttribute('href', '/t/oficina-beta');
	});

	it('quem não tem nenhuma vê só o formulário', async () => {
		await renderPage();
		await expect.element(field()).toBeVisible();
		expect(page.getByText('Você já participa de').query()).toBeNull();
	});
});
