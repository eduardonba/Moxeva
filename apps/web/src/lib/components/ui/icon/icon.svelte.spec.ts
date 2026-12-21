import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Trash from 'phosphor-svelte/lib/Trash';
import { Icon } from './index.js';

describe('Icon', () => {
	it('sem rótulo é decorativo', async () => {
		const { container } = await render(Icon, { icon: Trash });
		const svg = container.querySelector('svg');
		expect(svg?.getAttribute('aria-hidden')).toBe('true');
		expect(svg?.getAttribute('width')).toBe('20');
	});
	it('com rótulo é uma imagem com nome', async () => {
		await render(Icon, { icon: Trash, label: 'Excluir', size: 'sm' });
		const img = page.getByRole('img', { name: 'Excluir' });
		await expect.element(img).toBeVisible();
		await expect.element(img).toHaveAttribute('width', '16');
	});
});
