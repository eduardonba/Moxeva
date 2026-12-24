import { describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Harness from './NativeSelectHarness.test.svelte';

const select = () => page.getByRole('combobox', { name: 'Função' });

describe('NativeSelect', () => {
	it('tem o rótulo, a descrição e o erro do Field', async () => {
		await render(Harness, { error: 'Escolha uma das funções.' });
		await expect.element(select()).toHaveValue('viewer');
		await expect.element(select()).toHaveAttribute('aria-invalid', 'true');
		await expect
			.element(select())
			.toHaveAccessibleDescription('O que a pessoa pode fazer. Escolha uma das funções.');
	});

	it('muda pelo teclado', async () => {
		await render(Harness);
		await userEvent.tab();
		await expect.element(select()).toHaveFocus();
		await userEvent.keyboard('{ArrowUp}');
		await expect.element(page.getByTestId('value')).toHaveTextContent('sales');
	});

	it('envia a opção escolhida com o nome do campo', async () => {
		const { container } = await render(Harness);
		await select().selectOptions('Administrador');
		await expect.element(page.getByTestId('value')).toHaveTextContent('admin');
		expect(container.querySelector<HTMLSelectElement>('select')!.name).toBe('role');
	});
});
