<!-- Carrega o LayerChart sob demanda (chunk separado) e mostra um Skeleton enquanto isso. -->
<script lang="ts">
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import type { LineChartProps } from './types.js';

	let props: LineChartProps = $props();

	const chart = import('./LineChart.svelte');
</script>

{#await chart}
	<Skeleton class="h-56 w-full" />
{:then { default: LineChart }}
	<LineChart {...props} />
{:catch}
	<p
		class="flex h-56 items-center justify-center rounded-md border border-dashed border-line text-sm text-fg-muted"
	>
		Não foi possível carregar o gráfico.
	</p>
{/await}
