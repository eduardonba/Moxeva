<script lang="ts">
	import Package from 'phosphor-svelte/lib/Package';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import CatalogTable from '#lib/features/catalog/CatalogTable.svelte';
	import { KIND_OPTIONS } from '#lib/features/catalog/item.js';
	import ListFilters from '#lib/features/records/ListFilters.svelte';
	import RecordList from '#lib/features/records/RecordList.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const canWrite = $derived(data.tenant.permissions.includes('catalog.write'));
	const address = $derived(resolve('/(app)/t/[slug=slug]/catalogo', { slug }));
	const href = (id: string) => resolve('/(app)/t/[slug=slug]/catalogo/[id=uuid]', { slug, id });
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: catálogo`)}</title>
</svelte:head>

{#snippet create(label: string)}
	<Button variant="primary" href={resolve('/(app)/t/[slug=slug]/catalogo/novo', { slug })}>
		{label}
	</Button>
{/snippet}
{#snippet add()}{@render create('Novo item')}{/snippet}
{#snippet addFirst()}{@render create('Cadastrar item')}{/snippet}

<PageHeader
	title="Catálogo"
	description="Produtos e serviços que entram nos orçamentos."
	actions={canWrite ? add : undefined}
/>

<FormAlert message={data.done ? { kind: 'success', text: data.done } : undefined} />

<ListFilters
	{address}
	label="Buscar"
	placeholder="Nome ou código"
	kinds={KIND_OPTIONS}
	query={data.query}
/>

<RecordList
	records={data.items}
	query={data.query}
	{address}
	noun={{ one: 'item', many: 'itens' }}
	empty={{
		icon: Package,
		title: 'O catálogo está vazio',
		description: 'Os produtos e serviços cadastrados aparecem aqui, com o preço.',
		action: canWrite ? addFirst : undefined
	}}
>
	{#snippet children(items)}
		<CatalogTable {items} {href} />
	{/snippet}
</RecordList>
