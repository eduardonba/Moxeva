import { afterEach, describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import TenantSwitcher from './TenantSwitcher.svelte';

const LUME = { slug: 'atelie-lume', name: 'Ateliê Lume', role: 'owner' as const, suspended: false };
const BETA = {
	slug: 'oficina-beta',
	name: 'Oficina Beta',
	role: 'viewer' as const,
	suspended: false
};

const renderSwitcher = (current = LUME, tenants = [LUME, BETA]) =>
	render(TenantSwitcher, { current, tenants });
const trigger = () => page.getByRole('button', { name: /^Trocar de empresa/ });
const item = (name: string) => page.getByRole('menuitem', { name });

afterEach(async () => {
	await page.viewport(1280, 800);
});

describe('TenantSwitcher', () => {
	it('mostra a empresa atual e lista as outras, com a atual marcada', async () => {
		await renderSwitcher();
		await expect.element(trigger()).toHaveAccessibleName('Trocar de empresa, atual: Ateliê Lume');
		await expect.element(trigger()).toHaveTextContent('Ateliê Lume');

		await trigger().click();
		await expect.element(item('Ateliê Lume')).toHaveAttribute('aria-current', 'true');
		await expect.element(item('Ateliê Lume')).toHaveAttribute('href', '/t/atelie-lume');
		await expect.element(item('Oficina Beta')).toHaveAttribute('href', '/t/oficina-beta');
		await expect.element(item('Oficina Beta')).not.toHaveAttribute('aria-current');
	});

	// Carregar o link já conta como abrir a empresa, e o próximo login iria para ela.
	it('passar o mouse não carrega a empresa', async () => {
		await renderSwitcher();
		await trigger().click();
		const link = item('Oficina Beta').element();
		expect(link.closest('[data-sveltekit-preload-data="false"]')).not.toBeNull();
	});

	it('termina com criar empresa', async () => {
		await renderSwitcher();
		await trigger().click();
		await expect.element(item('Criar empresa')).toHaveAttribute('href', '/empresas/nova');
		const items = page.getByRole('menuitem').elements();
		expect(items.at(-1)).toBe(item('Criar empresa').element());
	});

	it('funciona só com o teclado', async () => {
		await renderSwitcher();
		await userEvent.tab();
		await expect.element(trigger()).toHaveFocus();
		await userEvent.keyboard('{Enter}');
		await expect.element(item('Ateliê Lume')).toHaveFocus();
		await userEvent.keyboard('{ArrowDown}');
		await expect.element(item('Oficina Beta')).toHaveFocus();

		const opened = vi.fn((event: Event) => event.preventDefault());
		item('Oficina Beta').element().addEventListener('click', opened);
		await userEvent.keyboard('{Enter}');
		expect(opened).toHaveBeenCalledOnce();
	});

	it('nome de 80 letras é cortado, no botão e na lista', async () => {
		await page.viewport(375, 812);
		const long = { ...LUME, name: 'Marcenaria e Reformas do Bairro Alto '.repeat(3).slice(0, 80) };
		await renderSwitcher(long, [long, BETA]);
		await trigger().click();
		await expect.element(item('Criar empresa')).toBeVisible();
		for (const element of [trigger().element(), page.getByRole('menu').element()]) {
			const box = element.getBoundingClientRect();
			expect(box.left).toBeGreaterThanOrEqual(0);
			expect(box.right).toBeLessThanOrEqual(375);
		}
		const root = document.documentElement;
		expect(root.scrollWidth).toBeLessThanOrEqual(root.clientWidth);
	});

	it('com muitas empresas a lista rola e criar empresa continua à vista', async () => {
		await page.viewport(1280, 600);
		const many = Array.from({ length: 100 }, (_, index) => ({
			slug: `empresa-${index}`,
			name: `Empresa ${index}`,
			role: 'viewer' as const,
			suspended: false
		}));
		await renderSwitcher(LUME, [LUME, ...many]);
		await trigger().click();
		await expect.element(item('Criar empresa')).toBeInViewport();
		const menu = page.getByRole('menu').element().getBoundingClientRect();
		expect(menu.bottom).toBeLessThanOrEqual(600);
	});
});
