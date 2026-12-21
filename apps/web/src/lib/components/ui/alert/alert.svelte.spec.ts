import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import AlertHarness from './AlertHarness.test.svelte';

describe('Alert', () => {
	it('danger usa role="alert"', async () => {
		await render(AlertHarness, { variant: 'danger' });
		await expect
			.element(page.getByRole('alert'))
			.toHaveTextContent('Título do alerta Detalhe do alerta');
	});

	it.each(['info', 'success', 'warning'] as const)('%s usa role="status"', async (variant) => {
		await render(AlertHarness, { variant });
		await expect
			.element(page.getByRole('status'))
			.toHaveTextContent('Título do alerta Detalhe do alerta');
	});

	it('o ícone é decorativo', async () => {
		const { container } = await render(AlertHarness, { variant: 'warning' });
		expect(container.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
	});
});
