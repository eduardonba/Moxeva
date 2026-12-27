<!-- Propostas de uma página da lista. No celular, o resto vai embaixo do título. -->
<script lang="ts">
	import { StatusPill } from '#lib/components/ui/status-pill/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { formatCurrency, formatDay } from '#lib/utils/format.js';
	import type { ProposalSummary } from './proposal.js';

	let {
		proposals,
		href
	}: {
		proposals: ProposalSummary[];
		/** Endereço já resolvido (resolve() de $app/paths) de uma proposta. */
		href: (id: string) => string;
	} = $props();
</script>

<Table.Root class="table-fixed">
	<Table.Caption class="sr-only">Propostas</Table.Caption>
	<Table.Header>
		<Table.Row>
			<Table.Head class="w-20 max-sm:hidden">Número</Table.Head>
			<Table.Head class="w-20 max-lg:hidden">Versão</Table.Head>
			<Table.Head>Título</Table.Head>
			<Table.Head class="max-md:hidden">Cliente</Table.Head>
			<Table.Head class="w-28 max-sm:hidden">Situação</Table.Head>
			<Table.Head class="w-28 max-lg:hidden">Validade</Table.Head>
			<Table.Head class="w-32 text-right sm:w-44">Total</Table.Head>
		</Table.Row>
	</Table.Header>
	<Table.Body>
		{#each proposals as { id, number, version, title, customer, state, valid_until, total } (id)}
			<Table.Row>
				<Table.Cell class="tabular-nums max-sm:hidden">{number}</Table.Cell>
				<Table.Cell class="tabular-nums max-lg:hidden">{version}</Table.Cell>
				<Table.Cell>
					<!-- eslint-disable svelte/no-navigation-without-resolve -- href vem resolvido do chamador -->
					<a href={href(id)} {title} class="block truncate font-medium hover:underline">{title}</a>
					<!-- eslint-enable svelte/no-navigation-without-resolve -->
					<p class="truncate text-fg-muted sm:hidden">
						Nº {number}{version > 1 ? `, versão ${version}` : ''} · {customer.name}
					</p>
					<StatusPill status={state} class="mt-1 sm:hidden" />
				</Table.Cell>
				<Table.Cell class="max-md:hidden">
					<p class="truncate" title={customer.name}>{customer.name}</p>
				</Table.Cell>
				<Table.Cell class="max-sm:hidden"><StatusPill status={state} /></Table.Cell>
				<Table.Cell class="whitespace-nowrap tabular-nums max-lg:hidden">
					{valid_until ? formatDay(valid_until) : '—'}
				</Table.Cell>
				<Table.Cell class="text-right wrap-anywhere tabular-nums">
					{total === null ? '—' : formatCurrency(total)}
				</Table.Cell>
			</Table.Row>
		{/each}
	</Table.Body>
</Table.Root>
