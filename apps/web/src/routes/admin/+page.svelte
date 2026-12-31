<script lang="ts">
	import Buildings from 'phosphor-svelte/lib/Buildings';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import { STATE_OPTIONS } from '#lib/features/platform/platform.js';
	import TenantTable from '#lib/features/platform/TenantTable.svelte';
	import ListFilters from '#lib/features/records/ListFilters.svelte';
	import RecordList from '#lib/features/records/RecordList.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const address = resolve('/admin');
</script>

<svelte:head>
	<title>{pageTitle('Administração: empresas')}</title>
</svelte:head>

<PageHeader title="Empresas" />

<ListFilters
	{address}
	label="Buscar"
	placeholder="Nome, endereço ou e-mail de um Dono"
	kindLabel="Plano"
	kinds={data.plans.map(({ key, name }) => ({ value: key, label: name }))}
	states={STATE_OPTIONS}
	archivable={false}
	query={data.query}
/>

<RecordList
	records={data.tenants}
	query={data.query}
	{address}
	noun={{ one: 'empresa', many: 'empresas' }}
	empty={{
		icon: Buildings,
		title: 'Nenhuma empresa ainda',
		description: 'As empresas criadas no Moxeva aparecem aqui.'
	}}
>
	{#snippet children(tenants)}
		<TenantTable {tenants} />
	{/snippet}
</RecordList>
