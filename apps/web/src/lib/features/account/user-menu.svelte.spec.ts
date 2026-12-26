import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { tabDraft } from '#lib/utils/tab-draft.js';
import UserMenu from './UserMenu.svelte';

const renderMenu = () => render(UserMenu, { name: 'Ana', email: 'ana@exemplo.com' });
const open = () => page.getByRole('button', { name: 'Menu da conta de Ana' }).click();

describe('UserMenu', () => {
	it('leva à conta, à segurança e às empresas', async () => {
		await renderMenu();
		await open();
		await expect.element(page.getByText('ana@exemplo.com')).toBeVisible();
		await expect
			.element(page.getByRole('menuitem', { name: 'Minha conta' }))
			.toHaveAttribute('href', '/conta');
		await expect
			.element(page.getByRole('menuitem', { name: 'Segurança' }))
			.toHaveAttribute('href', '/conta/seguranca');
		await expect
			.element(page.getByRole('menuitem', { name: 'Suas empresas' }))
			.toHaveAttribute('href', '/empresas');
	});

	it('sair envia um POST, e não um link', async () => {
		const { container } = await renderMenu();
		const form = container.querySelector('form')!;
		expect(form.method).toBe('post');
		expect(form.getAttribute('action')).toBe('/sair');
		const submitted = vi.fn((event: SubmitEvent) => event.preventDefault());
		form.addEventListener('submit', submitted);
		await open();
		await page.getByRole('menuitem', { name: 'Sair' }).click();
		expect(submitted).toHaveBeenCalledOnce();
	});

	it('sair apaga antes o que foi digitado nesta aba', async () => {
		const draft = tabDraft('orcamento:1', 'ana@exemplo.com');
		draft.write('Reforma');
		const { container } = await renderMenu();
		let kept: unknown = 'não enviou';
		container.querySelector('form')!.addEventListener('submit', (event) => {
			event.preventDefault();
			kept = draft.read();
		});
		await open();
		await page.getByRole('menuitem', { name: 'Sair' }).click();
		expect(kept).toBeUndefined();
	});
});
