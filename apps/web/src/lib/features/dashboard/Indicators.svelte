<!-- Os cinco números do painel, cada um com a definição do que ele conta. -->
<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import { formatCurrency } from '#lib/utils/format.js';
	import { formatConversion, type Dashboard } from './dashboard.js';

	let { dashboard }: { dashboard: Dashboard } = $props();

	const count = new Intl.NumberFormat('pt-BR');

	const cards = $derived.by(() => {
		const { customers, budgets, open, approved, closed, conversion } = dashboard;
		const amount = ({ count: quantity, total }: Dashboard['open']) => ({
			value: count.format(quantity),
			total: formatCurrency(total)
		});
		return [
			{ label: 'Clientes', value: count.format(customers), meaning: 'Clientes ativos hoje' },
			{ label: 'Orçamentos', ...amount(budgets), meaning: 'Criados no período' },
			{ label: 'Propostas em aberto', ...amount(open), meaning: 'Enviadas e no prazo, hoje' },
			{ label: 'Propostas aprovadas', ...amount(approved), meaning: 'Aprovadas no período' },
			{
				label: 'Taxa de conversão',
				value: formatConversion(conversion),
				meaning: closed
					? `Aprovados entre os encerrados: ${count.format(approved.count)}\u00a0de\u00a0${count.format(closed)}`
					: 'Nenhuma proposta encerrada no período'
			}
		] as { label: string; value: string; total?: string; meaning: string }[];
	});
</script>

<dl class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5">
	{#each cards as { label, value, total, meaning } (label)}
		<Card.Root class="flex min-w-0 flex-col gap-1 p-4">
			<dt class="text-sm font-medium text-fg-muted">{label}</dt>
			<dd class="text-2xl font-semibold tracking-tight wrap-anywhere">{value}</dd>
			{#if total}<dd class="text-sm wrap-anywhere tabular-nums">{total}</dd>{/if}
			<dd class="mt-auto pt-1 text-xs text-fg-muted">{meaning}</dd>
		</Card.Root>
	{/each}
</dl>
