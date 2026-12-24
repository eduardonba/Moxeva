import { describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { PasswordInput } from './index.js';

const field = () => page.getByRole('textbox', { name: 'Senha', exact: true });

describe('PasswordInput', () => {
	it('começa escondida e mostra ao clicar, sem perder o valor', async () => {
		const { container } = await render(PasswordInput, { 'aria-label': 'Senha' });
		const input = container.querySelector('input')!;
		expect(input.type).toBe('password');
		// O botão chega depois do campo, e o nome dele também tem "senha".
		await expect.element(page.getByRole('button', { name: 'Mostrar senha' })).toBeVisible();
		await userEvent.fill(field(), 'uma frase longa');

		await page.getByRole('button', { name: 'Mostrar senha' }).click();
		await expect.element(field()).toHaveValue('uma frase longa');
		expect(input.type).toBe('text');

		const hide = page.getByRole('button', { name: 'Ocultar senha' });
		await expect.element(hide).toHaveAttribute('aria-pressed', 'true');
		await hide.click();
		expect(input.type).toBe('password');
		expect(input.value).toBe('uma frase longa');
	});

	it('funciona pelo teclado e o foco continua no botão', async () => {
		const { container } = await render(PasswordInput, { 'aria-label': 'Senha' });
		// O botão chega depois do campo.
		await expect.element(page.getByRole('button', { name: 'Mostrar senha' })).toBeVisible();
		container.querySelector('input')!.focus();
		await userEvent.keyboard('{Tab}{Enter}');
		await expect.element(page.getByRole('button', { name: 'Ocultar senha' })).toHaveFocus();
		expect(container.querySelector('input')!.type).toBe('text');
	});

	it('o botão não envia o formulário', async () => {
		await render(PasswordInput, { 'aria-label': 'Senha' });
		await expect
			.element(page.getByRole('button', { name: 'Mostrar senha' }))
			.toHaveAttribute('type', 'button');
	});
});
