import { describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import TableHarness from './TableHarness.test.svelte';

describe('Table', () => {
	it('cabeçalhos são th com scope="col"', async () => {
		const { container } = await render(TableHarness);
		const heads = [...container.querySelectorAll('th')];
		expect(heads.map((th) => th.getAttribute('scope'))).toEqual(['col', 'col', 'col']);
		await expect.element(page.getByRole('table', { name: 'Propostas' })).toBeVisible();
	});

	it('valores numéricos alinham à direita com algarismos tabulares', async () => {
		await render(TableHarness);
		const cell = page.getByRole('cell', { name: 'R$ 1.234,50' });
		await expect.element(cell).toHaveClass(/tabular-nums/);
		await expect.element(cell).toHaveClass(/text-right/);
	});

	it('coluna ordenável anuncia a direção e responde ao teclado', async () => {
		const onsort = vi.fn();
		await render(TableHarness, { onsort });
		const sorted = page.getByRole('columnheader', { name: 'Cliente' });
		await expect.element(sorted).toHaveAttribute('aria-sort', 'ascending');
		await expect
			.element(page.getByRole('columnheader', { name: 'Status' }))
			.toHaveAttribute('aria-sort', 'none');
		await expect
			.element(page.getByRole('columnheader', { name: 'Total' }))
			.not.toHaveAttribute('aria-sort');

		(sorted.getByRole('button').element() as HTMLElement).focus();
		await userEvent.keyboard('{Enter}');
		expect(onsort).toHaveBeenCalledOnce();
	});

	it('linha selecionada fica destacada', async () => {
		const { container } = await render(TableHarness, { rows: 2 });
		const [first, second] = [...container.querySelectorAll('tbody tr')];
		expect(first.getAttribute('data-state')).toBe('selected');
		expect(second.getAttribute('data-state')).toBeNull();
		expect(getComputedStyle(first).backgroundColor).not.toBe(
			getComputedStyle(second).backgroundColor
		);
	});

	it('o cabeçalho continua visível ao rolar, e a área de rolagem recebe foco', async () => {
		const { container } = await render(TableHarness, { rows: 30 });
		const region = page.getByRole('region', { name: 'Propostas' });
		await expect.element(region).toHaveAttribute('tabindex', '0');
		const scroller = region.element();
		scroller.scrollTop = 300;
		expect(scroller.scrollTop).toBe(300);
		const head = container.querySelector('th')!.getBoundingClientRect();
		expect(Math.abs(head.top - scroller.getBoundingClientRect().top)).toBeLessThanOrEqual(2);
	});

	it('tabela que cabe na tela não vira parada de teclado', async () => {
		await render(TableHarness);
		await expect.element(page.getByRole('table', { name: 'Propostas' })).toBeVisible();
		expect(page.getByRole('region').query()).toBeNull();
	});

	it('estado vazio ocupa a largura toda', async () => {
		const { container } = await render(TableHarness, { state: 'empty' });
		await expect.element(page.getByText('Nenhuma proposta')).toBeVisible();
		expect(container.querySelector('tbody td')!.getAttribute('colspan')).toBe('3');
	});

	it('carregando mostra linhas de esqueleto escondidas do leitor de tela', async () => {
		const { container } = await render(TableHarness, { state: 'loading' });
		const rows = [...container.querySelectorAll('tbody tr')];
		expect(rows).toHaveLength(4);
		expect(rows.every((row) => row.getAttribute('aria-hidden') === 'true')).toBe(true);
		expect(rows[0].querySelectorAll('td')).toHaveLength(3);
	});
});
