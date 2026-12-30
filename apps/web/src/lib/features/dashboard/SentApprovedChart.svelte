<!--
  O valor enviado e o aprovado ao longo do período. O gráfico só é baixado quando chega perto da
  tela. A tabela tem os mesmos números, para quem usa leitor de tela ou está sem JavaScript.
-->
<script lang="ts">
	import { LazyLineChart, type ChartSeries } from '#lib/components/ui/chart/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { formatCurrency } from '#lib/utils/format.js';
	import { axisLabel, pointLabel, stepName, type Period, type Point } from './dashboard.js';

	let { points, period }: { points: Point[]; period: Period } = $props();

	const SERIES: ChartSeries[] = [
		{ key: 'sent', label: 'Enviado', color: 1 },
		{ key: 'approved', label: 'Aprovado', color: 2 }
	];
	/** No eixo cabe "10 mil", e não "R$ 10.000,00". */
	const short = new Intl.NumberFormat('pt-BR', { notation: 'compact', maximumFractionDigits: 1 });

	const label = $derived(`Valor enviado e aprovado por ${stepName(period)}, em reais`);
	const data = $derived(points.map((point) => ({ ...point, name: axisLabel(point.day, period) })));
	const empty = $derived(
		points.every(({ sent, approved }) => Number(sent) === 0 && Number(approved) === 0)
	);

	let near = $state(false);

	function watch(node: HTMLElement) {
		const observer = new IntersectionObserver(
			(entries) => {
				if (!entries.some(({ isIntersecting }) => isIntersecting)) return;
				near = true;
				observer.disconnect();
			},
			{ rootMargin: '200px' }
		);
		observer.observe(node);
		return () => observer.disconnect();
	}
</script>

<section aria-labelledby="enviado-e-aprovado" class="flex min-w-0 flex-col gap-3">
	<div class="flex flex-col gap-1">
		<h2 id="enviado-e-aprovado" class="font-semibold">Enviado e aprovado</h2>
		<p class="text-sm text-fg-muted">
			Valor por {stepName(period)}, em reais. Cada orçamento conta uma vez, pela última versão
			enviada.
		</p>
	</div>
	{#if empty}
		<p
			class="rounded-lg border border-dashed border-line px-6 py-12 text-center text-sm text-fg-muted"
		>
			Nenhuma proposta enviada ou aprovada no período.
		</p>
	{:else}
		<!-- A altura já é a do gráfico pronto: o que vem abaixo não pula. Sem JavaScript, ele não vem. -->
		<div
			class="min-h-64 rounded-lg border border-line bg-surface p-4 noscript:hidden"
			{@attach watch}
		>
			{#if near}
				<LazyLineChart
					{data}
					x="name"
					series={SERIES}
					{label}
					formatValue={(value: number) => short.format(value)}
				/>
			{:else}
				<Skeleton class="h-56 w-full" />
			{/if}
		</div>
		<details>
			<summary
				class="w-fit cursor-pointer rounded-sm text-sm font-medium text-link hover:underline"
			>
				Ver os números
			</summary>
			<div class="max-w-2xl pt-3">
				<Table.Root containerClass="max-h-96">
					<Table.Caption class="sr-only">{label}</Table.Caption>
					<Table.Header>
						<Table.Row>
							<Table.Head>Quando</Table.Head>
							<Table.Head class="text-right">Enviado</Table.Head>
							<Table.Head class="text-right">Aprovado</Table.Head>
						</Table.Row>
					</Table.Header>
					<Table.Body>
						{#each points as { day, sent, approved } (day)}
							<Table.Row>
								<Table.Cell class="whitespace-nowrap tabular-nums">
									{pointLabel(day, period)}
								</Table.Cell>
								<Table.Cell class="text-right wrap-anywhere tabular-nums">
									{formatCurrency(sent)}
								</Table.Cell>
								<Table.Cell class="text-right wrap-anywhere tabular-nums">
									{formatCurrency(approved)}
								</Table.Cell>
							</Table.Row>
						{/each}
					</Table.Body>
				</Table.Root>
			</div>
		</details>
	{/if}
</section>
