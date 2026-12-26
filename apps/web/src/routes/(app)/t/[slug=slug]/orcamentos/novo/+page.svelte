<script lang="ts">
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import StartForm from '#lib/features/budgets/StartForm.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const list = $derived(resolve('/(app)/t/[slug=slug]/orcamentos', { slug }));
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: novo orçamento`)}</title>
</svelte:head>

<Breadcrumbs items={[{ label: 'Orçamentos', href: list }, { label: 'Novo orçamento' }]} />
<PageHeader title="Novo orçamento" description="Os itens e os descontos vêm em seguida." />
{#if data.unusable}
	<Alert.Root variant="warning"><Alert.Description>{data.unusable}</Alert.Description></Alert.Root>
{/if}

<!-- O que foi digitado para uma empresa não passa para a outra, ao trocar no seletor. -->
{#key slug}
	<StartForm
		data={data.form}
		{slug}
		customer={data.customer}
		canAddCustomer={data.tenant.permissions.includes('customers.write')}
		cancelHref={list}
		customersHref={resolve('/(app)/t/[slug=slug]/clientes', { slug })}
	/>
{/key}
