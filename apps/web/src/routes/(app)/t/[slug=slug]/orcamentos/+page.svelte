<script lang="ts">
	import Receipt from 'phosphor-svelte/lib/Receipt';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import BudgetTable from '#lib/features/budgets/BudgetTable.svelte';
	import { BUDGET_FILTERS } from '#lib/features/proposals/status.js';
	import ListFilters from '#lib/features/records/ListFilters.svelte';
	import RecordList from '#lib/features/records/RecordList.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const customer = $derived(data.customer);
	const canAdd = $derived(data.tenant.permissions.includes('budgets.write') && !customer?.archived);
	const address = $derived(resolve('/(app)/t/[slug=slug]/orcamentos', { slug }));
	const newHref = $derived(
		resolve('/(app)/t/[slug=slug]/orcamentos/novo', { slug }) +
			(customer ? `?cliente=${customer.id}` : '')
	);
	const href = (id: string) => resolve('/(app)/t/[slug=slug]/orcamentos/[id=uuid]', { slug, id });
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: orçamentos`)}</title>
</svelte:head>

{#snippet create(label: string)}
	<Button variant="primary" href={newHref}>{label}</Button>
{/snippet}
{#snippet add()}{@render create('Novo orçamento')}{/snippet}
{#snippet addFirst()}{@render create('Fazer um orçamento')}{/snippet}

<PageHeader title="Orçamentos" actions={canAdd ? add : undefined} />

<FormAlert message={data.deleted ? { kind: 'success', text: 'Orçamento excluído' } : undefined} />

{#if customer}
	<p class="flex flex-wrap gap-x-3 gap-y-1 text-sm">
		<span class="min-w-0 wrap-anywhere">
			Só os de
			<a
				href={resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]', { slug, id: customer.id })}
				class="font-medium underline underline-offset-2"
			>
				{customer.name}
			</a>
		</span>
		<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
		<a href={address} class="underline underline-offset-2">Ver de todos os clientes</a>
	</p>
{/if}

<ListFilters
	{address}
	label="Buscar"
	placeholder="Número, título, nome ou documento do cliente"
	states={BUDGET_FILTERS}
	query={data.query}
/>

<RecordList
	records={data.budgets}
	query={data.query}
	{address}
	noun={{ one: 'orçamento', many: 'orçamentos' }}
	empty={{
		icon: Receipt,
		title: customer ? 'Nenhum orçamento para este cliente' : 'Nenhum orçamento ainda',
		description: 'Os orçamentos aparecem aqui, do mais novo para o mais antigo.',
		action: canAdd ? addFirst : undefined
	}}
>
	{#snippet children(budgets)}
		<BudgetTable {budgets} {href} />
	{/snippet}
</RecordList>
