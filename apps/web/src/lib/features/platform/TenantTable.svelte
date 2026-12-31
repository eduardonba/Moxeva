<!-- Empresas de uma página da lista. No celular, tudo vai embaixo do nome. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { levelOf } from '#lib/features/billing/plan.js';
	import { formatDate, formatWhole } from '#lib/utils/format.js';
	import type { PlatformTenant } from './platform.js';

	let { tenants }: { tenants: PlatformTenant[] } = $props();

	const rows = $derived(
		tenants.map((tenant) => {
			const { plan, usage } = tenant;
			const line = (label: string, used: number, max: number | null) => ({
				label,
				text: max === null ? formatWhole(used) : `${formatWhole(used)} de ${formatWhole(max)}`,
				over: levelOf(used, max) === 'over'
			});
			return {
				...tenant,
				created: formatDate(tenant.created_at),
				use: [
					line('pessoas', usage.members, plan.max_members),
					line('clientes', usage.customers, plan.max_customers),
					line('propostas no mês', usage.proposals, plan.max_proposals_month)
				]
			};
		})
	);
</script>

{#snippet use(row: (typeof rows)[number])}
	<ul>
		{#each row.use as { label, text, over } (label)}
			<li class="tabular-nums">
				{text}
				{label}{#if over}, <span class="font-medium text-danger-fg">acima do limite</span>{/if}
			</li>
		{/each}
	</ul>
{/snippet}

{#snippet state(row: (typeof rows)[number])}
	{#if row.suspension}<Badge variant="danger">Suspensa</Badge>{:else}Em uso{/if}
{/snippet}

<Table.Root class="table-fixed">
	<Table.Caption class="sr-only">Empresas</Table.Caption>
	<Table.Header>
		<Table.Row>
			<Table.Head>Empresa</Table.Head>
			<Table.Head class="w-28 max-md:hidden">Criação</Table.Head>
			<Table.Head class="w-32 max-md:hidden">Plano</Table.Head>
			<Table.Head class="w-60 max-md:hidden">Uso</Table.Head>
			<Table.Head class="w-28 max-md:hidden">Situação</Table.Head>
		</Table.Row>
	</Table.Header>
	<Table.Body>
		{#each rows as row (row.slug)}
			<Table.Row>
				<Table.Cell>
					<a
						href={resolve('/admin/empresas/[slug=slug]', { slug: row.slug })}
						title={row.name}
						class="block truncate font-medium hover:underline"
					>
						{row.name}
					</a>
					<p class="truncate text-fg-muted" title={row.slug}>{row.slug}</p>
					<div class="mt-1 flex flex-col gap-1 md:hidden">
						<p class="tabular-nums">Plano {row.plan.name}. Criada em {row.created}.</p>
						{@render use(row)}
						<p>{@render state(row)}</p>
					</div>
				</Table.Cell>
				<Table.Cell class="whitespace-nowrap tabular-nums max-md:hidden">{row.created}</Table.Cell>
				<Table.Cell class="max-md:hidden">{row.plan.name}</Table.Cell>
				<Table.Cell class="max-md:hidden">{@render use(row)}</Table.Cell>
				<Table.Cell class="max-md:hidden">{@render state(row)}</Table.Cell>
			</Table.Row>
		{/each}
	</Table.Body>
</Table.Root>
