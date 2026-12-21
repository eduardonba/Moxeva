<script lang="ts">
	import { LazyLineChart, type ChartSeries } from '#lib/components/ui/chart/index.js';
	import CatalogSection from './CatalogSection.svelte';

	const DATA = [
		{ month: 'Jul', sent: 12, approved: 5 },
		{ month: 'Ago', sent: 18, approved: 8 },
		{ month: 'Set', sent: 15, approved: 9 },
		{ month: 'Out', sent: 22, approved: 12 },
		{ month: 'Nov', sent: 19, approved: 11 },
		{ month: 'Dez', sent: 26, approved: 15 }
	];
	const SERIES: ChartSeries[] = [
		{ key: 'sent', label: 'Propostas enviadas', color: 1 },
		{ key: 'approved', label: 'Propostas aprovadas', color: 2 }
	];
</script>

<CatalogSection
	id="grafico"
	title="Gráfico"
	description="Carregado sob demanda; mostra um esqueleto enquanto chega."
	sample
>
	<div class="rounded-lg border border-line bg-surface p-4">
		<LazyLineChart data={DATA} x="month" series={SERIES} label="Propostas por mês, exemplo" />
	</div>
</CatalogSection>
