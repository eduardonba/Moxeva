import { describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import MoneyHarness from './MoneyHarness.test.svelte';

describe('MoneyInput', () => {
	it('normaliza ao sair do campo e envia o decimal canônico', async () => {
		const { container } = await render(MoneyHarness);
		const input = page.getByLabelText('Preço');
		await input.fill('1234,5');
		await userEvent.tab();

		await expect.element(input).toHaveValue('1.234,50');
		expect(container.querySelector<HTMLInputElement>('input[type="hidden"]')?.value).toBe(
			'1234.50'
		);
		await expect.element(page.getByTestId('bound')).toHaveTextContent('1234.50');
	});

	it('texto inválido fica como está e o valor vira null', async () => {
		await render(MoneyHarness);
		const input = page.getByLabelText('Preço');
		await input.fill('abc');
		await userEvent.tab();

		await expect.element(input).toHaveValue('abc');
		await expect.element(page.getByTestId('bound')).toHaveTextContent('null');
	});

	it('mostra o valor inicial formatado e usa teclado decimal', async () => {
		await render(MoneyHarness, { initial: '99.9' });
		const input = page.getByLabelText('Preço');
		await expect.element(input).toHaveValue('99,90');
		await expect.element(input).toHaveAttribute('inputmode', 'decimal');
	});
});
