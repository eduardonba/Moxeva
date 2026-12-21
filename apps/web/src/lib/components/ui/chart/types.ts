/** Uma série do gráfico. `color` escolhe o token --chart-N (contraste ≥ 3:1 nos dois temas). */
export type ChartSeries = { key: string; label: string; color: 1 | 2 | 3 | 4 };

export type LineChartProps = {
	data: Record<string, unknown>[];
	x: string;
	series: ChartSeries[];
	/** Descrição acessível do gráfico (vira o aria-label do <svg>). */
	label: string;
	formatValue?: (n: number) => string;
	class?: string;
};
