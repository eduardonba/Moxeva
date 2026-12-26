import { describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import DecimalHarness from './DecimalHarness.test.svelte';

const input = () => page.getByLabelText('Quantidade');

describe('DecimalInput', () => {
	it('formata ao sair do campo', async () => {
		await render(DecimalHarness);
		await input().fill('1500,50');
		await expect.element(page.getByTestId('bound')).toHaveTextContent('1500,50');
		await userEvent.tab();
		await expect.element(input()).toHaveValue('1.500,5');
		await expect.element(input()).toHaveAttribute('inputmode', 'decimal');
	});

	it('só mostra o erro ao sair, e ele é lido junto com o campo', async () => {
		await render(DecimalHarness);
		await input().fill('1.5');
		await expect.element(input()).not.toHaveAttribute('aria-invalid');
		await userEvent.tab();
		await expect.element(input()).toHaveValue('1.5');
		await expect.element(input()).toHaveAttribute('aria-invalid', 'true');
		await expect.element(input()).toHaveAccessibleDescription('Use vírgula: 1,5.');

		await input().fill('1,5');
		await expect.element(input()).not.toHaveAttribute('aria-invalid');
		await expect.element(page.getByText('Use vírgula')).not.toBeInTheDocument();
	});

	it('mostra o valor trocado por fora', async () => {
		await render(DecimalHarness, { initial: 'x' });
		await input().click();
		await userEvent.tab();
		await expect.element(input()).toHaveAttribute('aria-invalid', 'true');
		await page.getByRole('button', { name: 'Carregar' }).click();
		await expect.element(input()).toHaveValue('2.000');
		await expect.element(input()).not.toHaveAttribute('aria-invalid');
	});
});
