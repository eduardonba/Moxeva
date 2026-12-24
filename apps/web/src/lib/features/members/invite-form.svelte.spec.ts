import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { Role } from '#lib/features/tenants/roles.js';
import { inviteSchema, type Invite } from '#lib/schemas/invitation.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import InviteForm from './InviteForm.svelte';

const renderForm = (roles: Role[] = ['admin', 'sales', 'viewer']) =>
	render(InviteForm, { data: defaults<Invite, FormMessage>(zod4(inviteSchema)), roles });
const email = () => page.getByRole('textbox', { name: 'E-mail' });
const role = () => page.getByRole('combobox', { name: 'Função' });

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
		await expect.element(role()).toHaveAccessibleDescription(/^Para quem cuida de clientes/);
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
});
