import { describe, expect, it } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import OverlayHarness from './OverlayHarness.test.svelte';

const focusOn = (name: string) => {
	const el = page.getByRole('button', { name }).element() as HTMLElement;
	el.focus();
	return el;
};

describe('camadas flutuantes', () => {
	it('Dialog fecha com Esc e devolve o foco ao botão', async () => {
		await render(OverlayHarness);
		const trigger = focusOn('Abrir diálogo');
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByRole('dialog', { name: 'Excluir cliente' })).toBeVisible();
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
		await expect.poll(() => document.activeElement).toBe(trigger);
	});

	it('Tab não sai do Dialog aberto', async () => {
		await render(OverlayHarness);
		focusOn('Abrir diálogo');
		await userEvent.keyboard('{Enter}');
		const dialog = page.getByRole('dialog', { name: 'Excluir cliente' });
		await expect.element(dialog).toBeVisible();
		for (let i = 0; i < 6; i++) {
			await userEvent.tab();
			expect(dialog.element().contains(document.activeElement)).toBe(true);
		}
	});

	it('Sheet fecha com Esc, prende o foco e devolve ao botão', async () => {
		await render(OverlayHarness);
		const trigger = focusOn('Abrir menu');
		await userEvent.keyboard('{Enter}');
		const sheet = page.getByRole('dialog', { name: 'Navegação' });
		await expect.element(sheet).toBeVisible();
		for (let i = 0; i < 4; i++) {
			await userEvent.tab();
			expect(sheet.element().contains(document.activeElement)).toBe(true);
		}
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
		await expect.poll(() => document.activeElement).toBe(trigger);
	});

	it('setas navegam no DropdownMenu e Esc fecha', async () => {
		await render(OverlayHarness);
		focusOn('Ações');
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByRole('menu')).toBeVisible();
		await userEvent.keyboard('{ArrowDown}');
		await expect.poll(() => document.activeElement?.textContent?.trim()).toBe('Duplicar');
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('menu')).not.toBeInTheDocument();
	});

	it('DropdownMenu com título abre e mostra o título', async () => {
		await render(OverlayHarness);
		focusOn('Ações');
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByRole('menu').getByText('Proposta')).toBeVisible();
	});

	it('Tooltip aparece no foco do teclado', async () => {
		await render(OverlayHarness);
		focusOn('Filtros');
		await userEvent.keyboard('{Shift>}{Tab}{/Shift}');
		await expect.element(page.getByRole('tooltip')).toHaveTextContent('Valores sem impostos');
	});

	it('Popover abre com Enter e fecha com Esc', async () => {
		await render(OverlayHarness);
		focusOn('Filtros');
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByText('Período')).toBeVisible();
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByText('Período')).not.toBeInTheDocument();
	});
});
