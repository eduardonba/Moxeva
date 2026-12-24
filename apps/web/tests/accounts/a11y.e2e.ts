import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { createTenant, expect, newEmail, readLink, signUp, test } from './helpers.js';

/** Verifica a tela nos dois temas e em duas larguras. */
async function check(page: Page, screen: string) {
	// Sem isto o axe mede as cores no meio da transição entre os temas.
	await page.emulateMedia({ reducedMotion: 'reduce' });
	for (const width of [1280, 375]) {
		await page.setViewportSize({ width, height: 800 });
		for (const theme of ['light', 'dark']) {
			await page.evaluate((value) => (document.documentElement.dataset.theme = value), theme);
			const { violations } = await new AxeBuilder({ page })
				.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
				.analyze();
			expect(violations, `${screen}, ${theme}, ${width}px`).toEqual([]);
		}
		const overflow = await page.evaluate(
			() => document.documentElement.scrollWidth - document.documentElement.clientWidth
		);
		expect(overflow, `rolagem horizontal em ${screen}, ${width}px`).toBe(0);
	}
}

test('telas públicas, com e sem erros', async ({ page }) => {
	test.slow(); // São 32 análises do axe: 8 telas, 2 temas e 2 larguras.
	await page.goto('/');
	await check(page, 'início');
	for (const [path, submit] of [
		['/entrar', 'Entrar'],
		['/cadastro', 'Continuar'],
		['/recuperar-senha', 'Enviar link']
	] as const) {
		await page.goto(path);
		await check(page, path);
		await page.getByRole('button', { name: submit }).click();
		await expect(page.locator('[aria-invalid="true"]').first()).toBeFocused();
		await check(page, `${path} com erro`);
	}
	await page.goto('/cadastro/confirmar?token=invalido');
	await check(page, 'link inválido');
});

test('telas abertas pelo link do e-mail', async ({ page }) => {
	const email = newEmail();
	await page.goto('/cadastro');
	await page.getByLabel('E-mail').fill(email);
	await page.getByRole('button', { name: 'Continuar' }).click();
	await expect(page.getByRole('heading', { name: 'Confira seu e-mail' })).toBeVisible();
	await check(page, 'confira seu e-mail');
	await page.goto(await readLink(email, '/cadastro/confirmar'));
	await page.getByRole('button', { name: 'Criar conta' }).click();
	await expect(page.getByLabel('Seu nome')).toBeFocused();
	await check(page, 'criar senha com erros');
});

test('área da conta', async ({ page }) => {
	await signUp(page);
	await page.goto('/conta');
	await check(page, '/conta');
	await page.goto('/conta/seguranca');
	await check(page, '/conta/seguranca');
	await page.getByRole('button', { name: /Menu da conta/ }).click();
	await expect(page.getByRole('menu')).toBeVisible();
	await check(page, 'menu da conta');
});

test('empresas', async ({ page }) => {
	test.slow(); // São 28 análises do axe: 7 telas, 2 temas e 2 larguras.
	await signUp(page);
	await check(page, 'criar empresa');
	await page.getByRole('button', { name: 'Criar empresa' }).click();
	await expect(page.getByLabel('Nome da empresa')).toBeFocused();
	await check(page, 'criar empresa com erro');
	await page.goto('/empresas');
	await check(page, 'lista vazia');

	const name = 'Marcenaria e Reformas do Bairro Alto '.repeat(3).slice(0, 80);
	const address = await createTenant(page, name);
	await check(page, 'início da empresa');
	await page.getByRole('button', { name: /^Trocar de empresa/ }).click();
	await expect(page.getByRole('menu')).toBeVisible();
	await check(page, 'seletor aberto');
	await page.goto(`${address}/configuracoes`);
	await check(page, 'configurações');
	await page.goto('/empresas');
	await check(page, 'lista de empresas');
});
