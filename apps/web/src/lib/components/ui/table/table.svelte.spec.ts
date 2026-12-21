import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import TableHarness from './TableHarness.test.svelte';

describe('Table', () => {
	it('cabeçalhos são th com scope="col"', async () => {
		const { container } = await render(TableHarness);
		const heads = [...container.querySelectorAll('th')];
		expect(heads.map((th) => th.getAttribute('scope'))).toEqual(['col', 'col']);
		await expect.element(page.getByRole('table', { name: 'Propostas' })).toBeVisible();
	});

	it('valores numéricos alinham à direita com algarismos tabulares', async () => {
		await render(TableHarness);
		const cell = page.getByRole('cell', { name: 'R$ 1.234,50' });
		await expect.element(cell).toHaveClass(/tabular-nums/);
		await expect.element(cell).toHaveClass(/text-right/);
	});
});
