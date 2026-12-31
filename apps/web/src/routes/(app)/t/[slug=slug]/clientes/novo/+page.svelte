<script lang="ts">
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import PlanNotice from '#lib/features/billing/PlanNotice.svelte';
	import CustomerForm from '#lib/features/customers/CustomerForm.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const list = $derived(resolve('/(app)/t/[slug=slug]/clientes', { slug }));
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: novo cliente`)}</title>
</svelte:head>

<Breadcrumbs items={[{ label: 'Clientes', href: list }, { label: 'Novo cliente' }]} />
<PageHeader title="Novo cliente" description="Só o nome é obrigatório." />
<PlanNotice text={data.planNotice} {slug} />

<!-- O que foi digitado para uma empresa não passa para a outra, ao trocar no seletor. -->
{#key slug}
	<CustomerForm
		data={data.form}
		submitLabel="Cadastrar"
		cancelHref={list}
		customerHref={(id: string) => resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]', { slug, id })}
	/>
{/key}
