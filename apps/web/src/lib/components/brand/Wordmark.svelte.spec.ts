import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Wordmark from './Wordmark.svelte';

describe('Wordmark', () => {
	it('mostra o nome Moxeva com rótulo acessível', async () => {
		await render(Wordmark);
		await expect.element(page.getByLabelText('Moxeva')).toHaveTextContent('Moxeva');
	});
	it('aceita o tamanho pequeno', async () => {
		await render(Wordmark, { size: 'sm' });
		await expect.element(page.getByLabelText('Moxeva')).toHaveClass(/text-sm/);
	});
});
