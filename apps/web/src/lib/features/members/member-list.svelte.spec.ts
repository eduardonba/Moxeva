import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { Role } from '#lib/features/tenants/roles.js';
import MemberList from './MemberList.svelte';

const member = (name: string, role: Role, more: object = {}) => ({
	id: `01a29fd5-236a-75ed-9575-${name.toLowerCase().padEnd(12, '0').slice(0, 12)}`,
	name,
	email: `${name.toLowerCase()}@exemplo.com`,
	role,
	is_self: false,
	manageable: false,
	joined_at: '2026-12-20T12:00:00Z',
	...more
});
const ANA = member('Ana', 'admin', { is_self: true });
const BIA = member('Bia', 'sales', { manageable: true });
const CAIO = member('Caio', 'owner');

const renderList = (members = [ANA, BIA, CAIO], roles: Role[] = ['admin', 'sales', 'viewer']) =>
	render(MemberList, { members, roles });
const manage = () => page.getByText(/^Gerenciar/);

afterEach(() => vi.restoreAllMocks());

describe('MemberList', () => {
	it('mostra nome, e-mail, função e quem é a própria pessoa', async () => {
		await renderList();
		const rows = page.getByRole('listitem');
		await expect
			.element(rows.nth(0))
			.toMatchTextContent(/Ana.*Você.*ana@exemplo\.com.*Administrador/);
		await expect.element(rows.nth(1)).toMatchTextContent(/Bia.*bia@exemplo\.com.*Vendas/);
		await expect.element(rows.nth(2)).toMatchTextContent(/Caio.*caio@exemplo\.com.*Dono/);
		expect(page.getByText('Você', { exact: true }).elements()).toHaveLength(1);
	});

	it('só quem a pessoa pode gerenciar tem Gerenciar', async () => {
		await renderList();
		expect(manage().elements()).toHaveLength(1);
		await expect.element(manage()).toMatchTextContent(/^Gerenciar\s+Bia$/);
	});

	it('mudar a função oferece só as que a pessoa pode dar e explica a escolhida', async () => {
		const { container } = await renderList();
		await manage().click();
		const role = page.getByRole('combobox', { name: 'Função' });
		await expect.element(role).toHaveValue('sales');
		const labels = [...container.querySelectorAll('option')].map((option) => option.label);
		expect(labels).toEqual(['Administrador', 'Vendas', 'Leitura']);
		await role.selectOptions('Leitura');
		await expect
			.element(role)
			.toHaveAccessibleDescription('Só consulta, sem mudar nada. Não vê a lista de membros.');
		const form = container.querySelector<HTMLFormElement>('form[action="?/funcao"]')!;
		expect(Object.fromEntries(new FormData(form))).toEqual({ id: BIA.id, role: 'viewer' });
	});

	it('remover pergunta antes e diz o que a pessoa perde', async () => {
		const send = vi.spyOn(window, 'fetch');
		await renderList();
		await manage().click();
		await page.getByRole('button', { name: 'Remover Bia' }).click();
		await expect
			.element(page.getByRole('dialog', { name: 'Remover Bia?' }))
			.toHaveAccessibleDescription(
				'Bia perde o acesso agora, e os convites que enviou são cancelados.'
			);
		expect(send).not.toHaveBeenCalled();
	});

	// A lista é atualizada depois de cada mudança, e a linha continua a mesma.
	it('quando a função muda na lista, a opção marcada muda junto', async () => {
		const { rerender } = await renderList([BIA]);
		await manage().click();
		await rerender({ members: [{ ...BIA, role: 'viewer' }] });
		await expect.element(page.getByRole('combobox', { name: 'Função' })).toHaveValue('viewer');
	});

	it('nome e e-mail de 80 letras cabem em 375 px', async () => {
		await page.viewport(375, 800);
		const long = { ...BIA, name: 'B'.repeat(80), email: `${'b'.repeat(80)}@exemplo.com` };
		await renderList([
			{ ...long, is_self: true },
			{ ...long, id: ANA.id }
		]);
		await manage().first().click();
		await expect.element(page.getByRole('combobox', { name: 'Função' })).toBeVisible();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(375);
	});
});
