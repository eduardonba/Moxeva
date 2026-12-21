import { afterEach, describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import ThemeSwitcher from './ThemeSwitcher.svelte';

afterEach(() => {
	document.cookie = 'moxeva-theme=; Path=/; Max-Age=0';
	delete document.documentElement.dataset.theme;
});

describe('ThemeSwitcher', () => {
	it('aplica e guarda o tema escolhido', async () => {
		await render(ThemeSwitcher);
		await page.getByRole('radio', { name: 'Escuro' }).click();

		expect(document.documentElement.dataset.theme).toBe('dark');
		expect(document.cookie).toContain('moxeva-theme=dark');
		await expect
			.element(page.getByRole('radio', { name: 'Escuro' }))
			.toHaveAttribute('aria-checked', 'true');
	});

	it('é um grupo de opções com rótulo', async () => {
		await render(ThemeSwitcher);
		await expect.element(page.getByRole('radiogroup', { name: 'Tema' })).toBeVisible();
	});

	it('as setas do teclado mudam a opção', async () => {
		document.documentElement.dataset.theme = 'system';
		await render(ThemeSwitcher);
		await page.getByRole('radio', { name: 'Sistema' }).click();
		await userEvent.keyboard('{ArrowLeft}');

		await expect
			.element(page.getByRole('radio', { name: 'Escuro' }))
			.toHaveAttribute('aria-checked', 'true');
		expect(document.documentElement.dataset.theme).toBe('dark');
	});
});
