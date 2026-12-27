<script lang="ts">
	import PaperPlaneTilt from 'phosphor-svelte/lib/PaperPlaneTilt';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import ProposalTable from '#lib/features/proposals/ProposalTable.svelte';
	import { PROPOSAL_FILTERS } from '#lib/features/proposals/status.js';
	import ListFilters from '#lib/features/records/ListFilters.svelte';
	import RecordList from '#lib/features/records/RecordList.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const address = $derived(resolve('/(app)/t/[slug=slug]/propostas', { slug }));
	const href = (id: string) => resolve('/(app)/t/[slug=slug]/propostas/[id=uuid]', { slug, id });
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: propostas`)}</title>
</svelte:head>

{#snippet budgets()}
	<Button href={resolve('/(app)/t/[slug=slug]/orcamentos', { slug })}>Ver orçamentos</Button>
{/snippet}

<PageHeader title="Propostas" />

<FormAlert message={data.deleted ? { kind: 'success', text: 'Rascunho excluído' } : undefined} />

<ListFilters
	{address}
	label="Buscar"
	placeholder="Número, título, nome ou documento do cliente"
	states={PROPOSAL_FILTERS}
	archivable={false}
	query={data.query}
/>

<RecordList
	records={data.proposals}
	query={data.query}
	{address}
	noun={{ one: 'proposta', many: 'propostas' }}
	empty={{
		icon: PaperPlaneTilt,
		title: 'Nenhuma proposta ainda',
		description: 'Elas nascem de um orçamento.',
		action: budgets
	}}
>
	{#snippet children(proposals)}
		<ProposalTable {proposals} {href} />
	{/snippet}
</RecordList>
