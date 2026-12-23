import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import FormAlert from './FormAlert.svelte';

describe('FormAlert', () => {
	it('mostra a confirmação que já veio com a página', async () => {
		await render(FormAlert, { message: { kind: 'success', text: 'Nome atualizado' } });
		await expect.element(page.getByRole('status')).toHaveTextContent('Nome atualizado');
		await expect.element(page.getByText('Nome atualizado')).toBeVisible();
	});

	it('não repete na página a confirmação que chega depois, que já aparece como aviso', async () => {
		const { rerender } = await render(FormAlert, {
			message: { kind: 'success', text: 'Nome atualizado' }
		});
		await rerender({ message: { kind: 'success', text: 'Nome atualizado' } });
		await expect.element(page.getByText('Nome atualizado')).not.toBeInTheDocument();
	});

	it('mostra o erro sempre', async () => {
		const { rerender } = await render(FormAlert, { message: undefined });
		await rerender({ message: { kind: 'error', text: 'Tente de novo' } });
		await expect.element(page.getByRole('alert')).toHaveTextContent('Tente de novo');
	});
});
