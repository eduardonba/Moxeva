import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { LazyLineChart, type ChartSeries } from './index.js';

const data = [
	{ month: 'Jan', proposals: 4, approved: 1 },
	{ month: 'Fev', proposals: 7, approved: 3 },
	{ month: 'Mar', proposals: 5, approved: 4 }
];
const series: ChartSeries[] = [
	{ key: 'proposals', label: 'Propostas enviadas', color: 1 },
	{ key: 'approved', label: 'Propostas aprovadas', color: 2 }
];
const label = 'Propostas por mês, exemplo';

describe('LazyLineChart', () => {
	it('mostra o skeleton e depois o gráfico com nome acessível', async () => {
		const { container } = await render(LazyLineChart, { data, x: 'month', series, label });
		expect(
			container.querySelector('[aria-hidden="true"].motion-safe\\:animate-pulse')
		).not.toBeNull();
		await expect
			.poll(() => container.querySelector(`svg[aria-label="${label}"]`), { timeout: 20_000 })
			.not.toBeNull();
		expect(container.querySelector('[aria-hidden="true"].motion-safe\\:animate-pulse')).toBeNull();
	});

	it('a legenda mostra o rótulo de cada série', async () => {
		await render(LazyLineChart, { data, x: 'month', series, label });
		for (const s of series) {
			await expect.element(page.getByText(s.label, { exact: true })).toBeVisible();
		}
	});

	it('desenha uma linha por série e a área só da série 1', async () => {
		const { container } = await render(LazyLineChart, { data, x: 'month', series, label });
		await expect
			.poll(() => container.querySelectorAll('path.chart-line').length, { timeout: 20_000 })
			.toBe(2);
		expect(container.querySelectorAll('path.chart-area').length).toBe(1);
	});
});
