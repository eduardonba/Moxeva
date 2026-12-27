<!-- Orçamentos de uma página da lista. No celular, número, cliente e data vão embaixo do título. -->
<script lang="ts">
	import { StatusPill } from '#lib/components/ui/status-pill/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { NO_PROPOSAL_LABEL } from '#lib/features/proposals/status.js';
	import { formatCurrency, formatDate } from '#lib/utils/format.js';
	import type { BudgetSummary } from './budget.js';

	let {
		budgets,
		href,
		showCustomer = true
	}: {
		budgets: BudgetSummary[];
		/** Endereço já resolvido (resolve() de $app/paths) de um orçamento. */
		href: (id: string) => string;
		/** Na página de um cliente, o nome dele se repetiria em toda linha. */
		showCustomer?: boolean;
	} = $props();

	const rows = $derived(
		budgets.map(({ id, number, title, customer, state, total, created_at }) => {
			const date = formatDate(created_at);
			const summary = [`Nº ${number}`, showCustomer && customer.name, date].filter(Boolean);
			return {
				id,
				number,
				title,
				customer: customer.name,
				date,
				state,
				total: formatCurrency(total),
				summary: summary.join(' · ')
			};
		})
	);
</script>

{#snippet situation(state: BudgetSummary['state'])}
	{#if state === 'none'}
		<span class="text-xs text-fg-muted">{NO_PROPOSAL_LABEL}</span>
	{:else}
		<StatusPill status={state} />
	{/if}
{/snippet}

<Table.Root class="table-fixed">
	<Table.Caption class="sr-only">Orçamentos</Table.Caption>
	<Table.Header>
		<Table.Row>
			<Table.Head class="w-20 max-sm:hidden">Número</Table.Head>
			<Table.Head>Título</Table.Head>
			{#if showCustomer}<Table.Head class="max-sm:hidden">Cliente</Table.Head>{/if}
			<Table.Head class="w-28 max-sm:hidden">Situação</Table.Head>
			<Table.Head class="w-28 max-lg:hidden">Data</Table.Head>
			<Table.Head class="w-32 text-right sm:w-44">Total</Table.Head>
		</Table.Row>
	</Table.Header>
	<Table.Body>
		{#each rows as row (row.id)}
			<Table.Row>
				<Table.Cell class="tabular-nums max-sm:hidden">{row.number}</Table.Cell>
				<Table.Cell>
					<!-- eslint-disable svelte/no-navigation-without-resolve -- href vem resolvido do chamador -->
					<a
						href={href(row.id)}
						title={row.title}
						class="block truncate font-medium hover:underline"
					>
						{row.title}
					</a>
					<!-- eslint-enable svelte/no-navigation-without-resolve -->
					<p class="truncate text-fg-muted sm:hidden">{row.summary}</p>
					<div class="mt-1 sm:hidden">{@render situation(row.state)}</div>
				</Table.Cell>
				{#if showCustomer}
					<Table.Cell class="max-sm:hidden">
						<p class="truncate" title={row.customer}>{row.customer}</p>
					</Table.Cell>
				{/if}
				<Table.Cell class="max-sm:hidden">{@render situation(row.state)}</Table.Cell>
				<Table.Cell class="whitespace-nowrap tabular-nums max-lg:hidden">{row.date}</Table.Cell>
				<Table.Cell class="text-right wrap-anywhere tabular-nums">{row.total}</Table.Cell>
			</Table.Row>
		{/each}
	</Table.Body>
</Table.Root>
