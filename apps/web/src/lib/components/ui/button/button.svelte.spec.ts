import { describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { createRawSnippet } from 'svelte';
import { Button } from './index.js';

const text = (value: string) => createRawSnippet(() => ({ render: () => `<span>${value}</span>` }));

describe('Button', () => {
	it('variante primary usa a cor de ação', async () => {
		await render(Button, { variant: 'primary', children: text('Salvar') });
		await expect.element(page.getByRole('button', { name: 'Salvar' })).toHaveClass(/bg-action/);
	});

	it('loading desabilita, marca aria-busy e não dispara onclick', async () => {
		const onclick = vi.fn();
		await render(Button, { loading: true, onclick, children: text('Salvar') });
		const button = page.getByRole('button', { name: 'Salvar' });
		await expect.element(button).toHaveAttribute('aria-busy', 'true');
		await expect.element(button).toBeDisabled();
		await button.click({ force: true });
		expect(onclick).not.toHaveBeenCalled();
	});

	it('com href vira link', async () => {
		await render(Button, { href: '/clientes', children: text('Clientes') });
		await expect
			.element(page.getByRole('link', { name: 'Clientes' }))
			.toHaveAttribute('href', '/clientes');
	});

	it('Tab chega ao botão e Enter dispara onclick', async () => {
		const onclick = vi.fn();
		await render(Button, { onclick, children: text('Enviar') });
		await userEvent.tab();
		await expect.element(page.getByRole('button', { name: 'Enviar' })).toHaveFocus();
		await userEvent.keyboard('{Enter}');
		expect(onclick).toHaveBeenCalledTimes(1);
	});
});
