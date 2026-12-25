import { describe, expect, it, vi } from 'vitest';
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

	it('texto inválido fica como está, e quem valida recebe o que foi digitado', async () => {
		await render(MoneyHarness);
		const input = page.getByLabelText('Preço');
		await input.fill('abc');
		await userEvent.tab();

		await expect.element(input).toHaveValue('abc');
		await expect.element(page.getByTestId('bound')).toHaveTextContent('abc');
	});

	it('campo vazio vira null', async () => {
		await render(MoneyHarness, { initial: '10.00' });
		await page.getByLabelText('Preço').fill(' ');
		await expect.element(page.getByTestId('bound')).toHaveTextContent('null');
	});

	it('com JavaScript, o valor vai uma vez só, no formato da API', async () => {
		const { container } = await render(MoneyHarness, { initial: '1234.50' });
		await expect.element(page.getByLabelText('Preço')).toHaveValue('1.234,50');
		expect(new FormData(container.querySelector('form')!).getAll('price')).toEqual(['1234.50']);
	});

	it('mostra o valor inicial formatado e usa teclado decimal', async () => {
		await render(MoneyHarness, { initial: '99.90' });
		const input = page.getByLabelText('Preço');
		await expect.element(input).toHaveValue('99,90');
		await expect.element(input).toHaveAttribute('inputmode', 'decimal');
	});

	it('Enter envia o valor que está na tela, sem precisar sair do campo', async () => {
		const onsend = vi.fn();
		await render(MoneyHarness, { initial: '100.00', onsend });
		const input = page.getByLabelText('Preço');
		await input.fill('150,00');
		await userEvent.keyboard('{Enter}');

		await expect.poll(() => onsend.mock.calls).toEqual([['150.00']]);
	});

	it('mostra o valor trocado por fora (dados carregados, formulário limpo)', async () => {
		await render(MoneyHarness, { initial: '100.00' });
		const input = page.getByLabelText('Preço');
		await page.getByRole('button', { name: 'Carregar' }).click();
		await expect.element(input).toHaveValue('2.500,00');
		await page.getByRole('button', { name: 'Limpar' }).click();
		await expect.element(input).toHaveValue('');
	});

	it('texto inválido é marcado ao sair do campo e desmarcado quando corrigido', async () => {
		await render(MoneyHarness);
		const input = page.getByLabelText('Preço');
		await input.fill('12.3');
		await expect.element(input).not.toHaveAttribute('aria-invalid');
		await userEvent.tab();
		await expect.element(input).toHaveAttribute('aria-invalid', 'true');
		await expect.element(page.getByTestId('invalid')).toHaveTextContent('true');

		await input.fill('12,34');
		await expect.element(input).not.toHaveAttribute('aria-invalid');
		await expect.element(page.getByTestId('invalid')).toHaveTextContent('false');
	});

	it('texto inválido não é enviado como campo vazio', async () => {
		const onsend = vi.fn();
		const { container } = await render(MoneyHarness, { onsend });
		await page.getByLabelText('Preço').fill('12.3');
		await userEvent.keyboard('{Enter}');

		await expect
			.poll(() => container.querySelector<HTMLInputElement>('input[type="hidden"]')?.value)
			.toBe('12.3');
		expect(container.querySelector('form')!.checkValidity()).toBe(false);
		expect(onsend).not.toHaveBeenCalled();
	});
});
