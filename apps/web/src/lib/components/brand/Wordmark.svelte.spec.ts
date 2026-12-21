import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Wordmark from './Wordmark.svelte';

// O nome é texto visível: sem aria-label (proibido em <span> sem papel; o axe acusa).
describe('Wordmark', () => {
	it('mostra o nome Moxeva como texto', async () => {
		await render(Wordmark);
		const name = page.getByText('Moxeva', { exact: true });
		await expect.element(name).toBeVisible();
		await expect.element(name).not.toHaveAttribute('aria-label');
	});
	it('aceita o tamanho pequeno', async () => {
		await render(Wordmark, { size: 'sm' });
		await expect.element(page.getByText('Moxeva', { exact: true })).toHaveClass(/text-sm/);
	});
});
