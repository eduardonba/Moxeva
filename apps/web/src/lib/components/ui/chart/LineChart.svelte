<!--
  Gráfico de linha (LayerChart) com as cores dos tokens. A série 1 também ganha área
  preenchida com o azul de apoio (token --selected-marker) a 20%. Legenda sempre visível. O eixo de
  baixo pula nomes até caberem sem encostar uns nos outros.
  Use LazyLineChart nas telas: este componente puxa o LayerChart inteiro.
-->
<script lang="ts">
	import { Area, Axis, Chart, Spline, Svg } from 'layerchart';
	import { cn } from '#lib/utils/cn.js';
	import type { LineChartProps } from './types.js';

	let { data, x, series, label, formatValue, class: className }: LineChartProps = $props();

	const STROKE = {
		1: 'stroke-chart-1',
		2: 'stroke-chart-2',
		3: 'stroke-chart-3',
		4: 'stroke-chart-4'
	} as const;
	const SWATCH = { 1: 'bg-chart-1', 2: 'bg-chart-2', 3: 'bg-chart-3', 4: 'bg-chart-4' } as const;

	const value = (key: string) => (d: Record<string, unknown>) => Number(d[key]);
	const maxValue = $derived(
		Math.max(0, ...data.flatMap((d) => series.map((s) => value(s.key)(d))))
	);
	const first = $derived(series.find((s) => s.color === 1));
</script>

<figure class={cn('flex flex-col gap-3', className)}>
	<div class="h-56 w-full">
		<Chart
			{data}
			{x}
			y={(d: Record<string, unknown>) => series.map((s) => value(s.key)(d))}
			yDomain={[0, maxValue || 1]}
			yNice
			padding={{ left: 'auto', bottom: 28, top: 8, right: 8 }}
		>
			<Svg aria-label={label} role="img">
				<Axis
					placement="left"
					grid={{ class: 'stroke-line' }}
					rule={false}
					format={formatValue}
					tickMarks={false}
					tickLabelProps={{ class: 'fill-fg-muted stroke-none text-xs' }}
				/>
				<Axis
					placement="bottom"
					rule={{ class: 'stroke-line' }}
					tickSpacing={72}
					tickOcclusion
					tickLength={8}
					tickMarks={false}
					tickLabelProps={{ class: 'fill-fg-muted stroke-none text-xs' }}
				/>
				{#if first}
					<Area y1={value(first.key)} class="chart-area fill-selected-marker/20" line={false} />
				{/if}
				{#each series as s (s.key)}
					<Spline y={value(s.key)} class={cn('chart-line fill-none stroke-2', STROKE[s.color])} />
				{/each}
			</Svg>
		</Chart>
	</div>
	<figcaption>
		<ul class="flex flex-wrap gap-x-4 gap-y-1 text-xs text-fg-muted">
			{#each series as s (s.key)}
				<li class="inline-flex items-center gap-1.5">
					<span class={cn('h-0.5 w-3 rounded-full', SWATCH[s.color])} aria-hidden="true"></span>
					{s.label}
				</li>
			{/each}
		</ul>
	</figcaption>
</figure>
