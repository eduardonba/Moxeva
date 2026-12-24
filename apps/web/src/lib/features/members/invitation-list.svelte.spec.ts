import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import InvitationList from './InvitationList.svelte';

const NOW = Date.parse('2026-12-24T12:00:00Z');
const OPEN = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	email: 'bia@exemplo.com',
	role: 'sales' as const,
	invited_by: 'Ana',
	expires_at: '2026-12-29T12:00:00Z',
	expired: false,
	manageable: true
};
const EXPIRED = {
	...OPEN,
	id: '01a29fd5-236a-75ed-9575-d0b687496ed3',
	email: 'caio@exemplo.com',
	expires_at: '2026-12-20T12:00:00Z',
	expired: true
};

afterEach(() => vi.restoreAllMocks());

describe('InvitationList', () => {
	it('mostra e-mail, função, quem convidou e o prazo', async () => {
		await render(InvitationList, { invitations: [OPEN, EXPIRED], now: NOW });
		const rows = page.getByRole('listitem');
		await expect
			.element(rows.nth(0))
			.toMatchTextContent(/bia@exemplo\.com.*Vendas.*Ana.*Vence em 5 dias/);
		await expect.element(rows.nth(1)).toMatchTextContent(/caio@exemplo\.com.*Vencido/);
	});

	it('cada botão diz de qual convite é', async () => {
		const { container } = await render(InvitationList, { invitations: [OPEN, EXPIRED], now: NOW });
		await expect
			.element(page.getByRole('button', { name: 'Reenviar convite para bia@exemplo.com' }))
			.toBeVisible();
		await expect
			.element(page.getByRole('button', { name: 'Cancelar convite para caio@exemplo.com' }))
			.toBeVisible();
		const form = container.querySelector<HTMLFormElement>('form[action="?/reenviar"]')!;
		expect(Object.fromEntries(new FormData(form))).toEqual({ id: OPEN.id });
	});

	it('cancelar pergunta antes, sem dois botões "Cancelar" no diálogo', async () => {
		const send = vi.spyOn(window, 'fetch');
		await render(InvitationList, { invitations: [OPEN], now: NOW });
		await page.getByRole('button', { name: 'Cancelar convite para bia@exemplo.com' }).click();
		const dialog = page.getByRole('dialog', { name: 'Cancelar o convite para bia@exemplo.com?' });
		await expect
			.element(dialog)
			.toHaveAccessibleDescription('O link que essa pessoa recebeu deixa de funcionar.');
		await expect.element(dialog.getByRole('button', { name: 'Cancelar convite' })).toBeVisible();
		await dialog.getByRole('button', { name: 'Voltar' }).click();
		await expect.element(dialog).not.toBeInTheDocument();
		expect(send).not.toHaveBeenCalled();
	});

	it('sem poder gerenciar, só mostra', async () => {
		await render(InvitationList, { invitations: [{ ...OPEN, manageable: false }], now: NOW });
		await expect.element(page.getByText('bia@exemplo.com')).toBeVisible();
		expect(page.getByRole('button').query()).toBeNull();
	});

	it('um e-mail enorme cabe em 375 px', async () => {
		await page.viewport(375, 800);
		const invitation = {
			...OPEN,
			email: `${'b'.repeat(80)}@exemplo.com`,
			invited_by: 'A'.repeat(80)
		};
		await render(InvitationList, { invitations: [invitation], now: NOW });
		await expect.element(page.getByRole('button').first()).toBeVisible();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(375);
	});
});
