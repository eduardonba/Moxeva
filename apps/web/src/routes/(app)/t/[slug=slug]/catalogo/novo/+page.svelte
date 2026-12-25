<script lang="ts">
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import CatalogForm from '#lib/features/catalog/CatalogForm.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const list = $derived(resolve('/(app)/t/[slug=slug]/catalogo', { slug }));
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: novo item`)}</title>
</svelte:head>

<Breadcrumbs items={[{ label: 'Catálogo', href: list }, { label: 'Novo item' }]} />
<PageHeader title="Novo item" />

<!-- O que foi digitado para uma empresa não passa para a outra, ao trocar no seletor. -->
{#key slug}
	<CatalogForm
		data={data.form}
		submitLabel="Cadastrar"
		itemHref={(id: string) => resolve('/(app)/t/[slug=slug]/catalogo/[id=uuid]', { slug, id })}
	>
		<Button href={list} variant="ghost">Cancelar</Button>
	</CatalogForm>
{/key}
