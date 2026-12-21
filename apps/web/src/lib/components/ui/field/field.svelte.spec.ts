import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import FieldHarness from './FieldHarness.test.svelte';

describe('Field', () => {
	it('liga o rótulo ao campo pelo for', async () => {
		await render(FieldHarness, { label: 'Nome' });
		await expect.element(page.getByRole('textbox', { name: 'Nome' })).toBeVisible();
	});

	it('erro marca o campo como inválido e o descreve', async () => {
		await render(FieldHarness, { label: 'Nome', error: 'Informe o nome' });
		const input = page.getByRole('textbox', { name: 'Nome' });
		await expect.element(input).toHaveAttribute('aria-invalid', 'true');
		await expect.element(input).toHaveAccessibleDescription('Informe o nome');
	});

	it('descrição também entra na descrição acessível', async () => {
		await render(FieldHarness, { label: 'E-mail', description: 'Usado para login' });
		await expect
			.element(page.getByRole('textbox', { name: 'E-mail' }))
			.toHaveAccessibleDescription('Usado para login');
	});

	it('obrigatório mostra indicador e marca aria-required', async () => {
		await render(FieldHarness, { label: 'Nome', required: true });
		await expect
			.element(page.getByRole('textbox', { name: 'Nome' }))
			.toHaveAttribute('aria-required', 'true');
		await expect.element(page.getByText('*')).toBeVisible();
	});
});
