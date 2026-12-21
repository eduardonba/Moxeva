import { describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import ChoiceHarness from './ChoiceHarness.test.svelte';

const formData = () =>
	new FormData(document.querySelector<HTMLFormElement>('[data-testid="form"]')!);

describe('controles de escolha', () => {
	it('espaço marca o Checkbox e o formulário envia on', async () => {
		await render(ChoiceHarness);
		const checkbox = page.getByRole('checkbox', { name: 'Aceito os termos' });
		(checkbox.element() as HTMLElement).focus();
		await userEvent.keyboard(' ');
		await expect.element(checkbox).toHaveAttribute('aria-checked', 'true');
		expect(formData().get('aceite')).toBe('on');
	});

	it('setas mudam a opção do RadioGroup', async () => {
		await render(ChoiceHarness);
		const monthly = page.getByRole('radio', { name: 'Mensal' });
		(monthly.element() as HTMLElement).focus();
		await userEvent.keyboard('{ArrowDown}');
		await expect
			.element(page.getByRole('radio', { name: 'Anual' }))
			.toHaveAttribute('aria-checked', 'true');
		expect(formData().get('plano')).toBe('anual');
	});

	it('Switch tem role switch e aria-checked', async () => {
		await render(ChoiceHarness);
		const toggle = page.getByRole('switch', { name: 'Receber avisos' });
		await expect.element(toggle).toHaveAttribute('aria-checked', 'false');
		await toggle.click();
		await expect.element(toggle).toHaveAttribute('aria-checked', 'true');
	});

	it('Select abre com Enter, navega com setas e escolhe com Enter', async () => {
		await render(ChoiceHarness);
		const trigger = page.getByRole('combobox', { name: 'Status' });
		(trigger.element() as HTMLElement).focus();
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByRole('listbox')).toBeVisible();
		await userEvent.keyboard('{ArrowDown}');
		await userEvent.keyboard('{Enter}');
		await expect.element(trigger).toHaveTextContent('Enviada');
		expect(formData().get('status')).toBe('sent');
	});
});
