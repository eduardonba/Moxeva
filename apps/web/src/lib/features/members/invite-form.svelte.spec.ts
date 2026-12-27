import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { Role } from '#lib/features/tenants/roles.js';
import { inviteSchema, type Invite } from '#lib/schemas/invitation.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { toastSuccess } from '#lib/utils/toast.js';
import InviteForm from './InviteForm.svelte';

const mocks = vi.hoisted((): { page: { url: URL; status: number; form: unknown } } => ({
	page: { url: new URL('https://app.exemplo/t/atelie-lume/membros'), status: 200, form: null }
}));
vi.mock('$app/state', () => ({ ...mocks, navigating: { to: null } }));
vi.mock('#lib/utils/toast.js', () => ({ toastSuccess: vi.fn() }));

const empty = () => defaults<Invite, FormMessage>(zod4(inviteSchema));
const renderForm = (roles: Role[] = ['admin', 'sales', 'viewer']) =>
	render(InviteForm, { data: empty(), roles });
const email = () => page.getByRole('textbox', { name: 'E-mail' });
const role = () => page.getByRole('combobox', { name: 'Função' });

beforeEach(() => {
	mocks.page.form = null;
	vi.mocked(toastSuccess).mockClear();
});
afterEach(() => vi.restoreAllMocks());

describe('InviteForm', () => {
	it('começa em Leitura e só oferece as funções que a pessoa pode dar', async () => {
		const { container } = await renderForm();
		await expect.element(role()).toHaveValue('viewer');
		const labels = [...container.querySelectorAll('option')].map((option) => option.label);
		expect(labels).toEqual(['Administrador', 'Vendas', 'Leitura']);
	});

	it('explica a função escolhida', async () => {
		await renderForm();
		await expect.element(role()).toHaveAccessibleDescription(/^Só consulta/);
		await role().selectOptions('Vendas');
		await expect
			.element(role())
			.toHaveAccessibleDescription(/^Cuida dos clientes, dos orçamentos e das propostas/);
	});

	it('e-mail inválido mostra o erro no campo, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderForm();
		await email().fill('bia');
		await page.getByRole('button', { name: 'Enviar convite' }).click();
		await expect.element(email()).toHaveAccessibleDescription('Informe um e-mail válido.');
		await expect.element(email()).toHaveFocus();
		expect(send).not.toHaveBeenCalled();
	});

	// A página chega do servidor com a confirmação escrita; o aviso no canto a repetiria.
	it('enviado antes de o JavaScript carregar, confirma só na página', async () => {
		const text = 'Convite enviado para bia@exemplo.com';
		mocks.page.form = {
			form: { ...empty(), valid: true, posted: true, message: { kind: 'success', text } }
		};
		await renderForm();
		await expect.element(page.getByRole('status')).toHaveTextContent(text);
		// O Superforms avisa que recebeu a resposta um instante depois de mostrá-la.
		await new Promise((resolve) => setTimeout(resolve, 50));
		expect(toastSuccess).not.toHaveBeenCalled();
	});
});
