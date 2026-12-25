<script lang="ts">
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import CustomerForm from '#lib/features/customers/CustomerForm.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const href = (id: string) => resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]', { slug, id });
	const customer = $derived(href(data.customer.id));
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: editar ${data.customer.name}`)}</title>
</svelte:head>

<Breadcrumbs
	items={[
		{ label: 'Clientes', href: resolve('/(app)/t/[slug=slug]/clientes', { slug }) },
		{ label: data.customer.name, href: customer },
		{ label: 'Editar' }
	]}
/>
<PageHeader title="Editar cliente" />

{#key data.customer.id}
	<CustomerForm data={data.form} submitLabel="Salvar" cancelHref={customer} customerHref={href} />
{/key}
