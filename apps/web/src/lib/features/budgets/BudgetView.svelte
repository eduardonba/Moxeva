<!-- Um orçamento só para ler. É também o que a página mostra antes de o JavaScript carregar. -->
<script lang="ts">
	import Detail from '#lib/features/records/Detail.svelte';
	import { formatQuantity } from '#lib/utils/decimal.js';
	import { formatCurrency, formatDay } from '#lib/utils/format.js';
	import type { BudgetDetails } from './budget.js';
	import BudgetTotals from './BudgetTotals.svelte';
	import { formatDiscount } from './discount.js';

	let {
		budget,
		customerHref
	}: {
		budget: BudgetDetails;
		/** Endereço já resolvido (resolve() de $app/paths) do cliente. */
		customerHref: string;
	} = $props();

	const items = $derived(
		budget.items.map((item) => ({
			name: item.name,
			description: item.description,
			amount: `${formatQuantity(item.quantity)} ${item.unit} × ${formatCurrency(item.unit_price)}`,
			discount: formatDiscount(item.discount),
			total: formatCurrency(item.total)
		}))
	);
</script>

<div class="flex max-w-3xl flex-col gap-6">
	<dl class="grid gap-4 text-sm sm:grid-cols-2">
		<Detail label="Título" class="sm:col-span-2">{budget.title}</Detail>
		<Detail label="Cliente">
			<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
			<a href={customerHref} class="underline underline-offset-2">{budget.customer.name}</a>
		</Detail>
		{#if budget.valid_until}
			<Detail label="Validade">{formatDay(budget.valid_until)}</Detail>
		{/if}
	</dl>
	<section aria-labelledby="itens" class="flex flex-col gap-3">
		<h2 id="itens" class="font-semibold">Itens</h2>
		{#if items.length}
			<ol class="text-sm">
				<!-- Pela posição: a API não dá identificador aos itens. -->
				{#each items as item, position (position)}
					<li class="flex items-baseline justify-between gap-4 border-t border-line py-3">
						<div class="flex min-w-0 flex-col gap-0.5">
							<p class="font-medium wrap-anywhere">{item.name}</p>
							{#if item.description}
								<p class="wrap-anywhere whitespace-pre-line text-fg-muted">{item.description}</p>
							{/if}
							<p class="wrap-anywhere text-fg-muted tabular-nums">
								{item.amount}{#if item.discount}, com desconto de {item.discount}{/if}
							</p>
						</div>
						<p class="max-w-1/2 shrink-0 text-right wrap-anywhere tabular-nums">{item.total}</p>
					</li>
				{/each}
			</ol>
		{:else}
			<p class="text-sm text-fg-muted">Nenhum item.</p>
		{/if}
	</section>
	<div class="w-full sm:max-w-72 sm:self-end"><BudgetTotals {...budget} /></div>
	{#if budget.notes}
		<dl class="text-sm"><Detail label="Observações">{budget.notes}</Detail></dl>
	{/if}
</div>
