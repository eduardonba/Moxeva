<!-- Subtotal, desconto e total, sempre como a API calculou. -->
<script lang="ts">
	import { formatCurrency } from '#lib/utils/format.js';

	let {
		subtotal,
		discount_total: discountTotal,
		total,
		fresh = true,
		note = ''
	}: {
		subtotal: string;
		discount_total: string;
		total: string;
		/** Se correspondem ao que está na tela. */
		fresh?: boolean;
		/** Por que não correspondem. */
		note?: string;
	} = $props();

	const lines = $derived([
		{ label: 'Subtotal', value: formatCurrency(subtotal) },
		{ label: 'Desconto', value: formatCurrency(discountTotal) },
		{ label: 'Total', value: formatCurrency(total) }
	]);
</script>

<div class="flex flex-col gap-2">
	<dl
		class={[
			'flex flex-col gap-1.5 text-sm transition-colors duration-(--duration-fast)',
			!fresh && 'text-fg-muted'
		]}
	>
		{#each lines as { label, value } (label)}
			<div
				class="flex items-baseline justify-between gap-4 last:mt-1 last:border-t last:border-line last:pt-2.5 last:text-base last:font-semibold"
			>
				<dt>{label}</dt>
				<dd class="text-right wrap-anywhere tabular-nums">{value}</dd>
			</div>
		{/each}
	</dl>
	<!-- Sempre na página, para o leitor de tela ouvir quando o texto muda. -->
	<p role="status" class="text-xs text-fg-muted">{note}</p>
</div>
