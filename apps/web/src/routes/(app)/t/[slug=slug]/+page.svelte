<!-- Início da empresa. Os números chegam com os módulos comerciais, quando houver dados reais. -->
<script lang="ts">
	import Buildings from 'phosphor-svelte/lib/Buildings';
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { EmptyState } from '#lib/components/ui/empty-state/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import { ROLE_LABEL } from '#lib/features/tenants/roles.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const canBudget = $derived(data.tenant.permissions.includes('budgets.write'));
	const canAddCustomer = $derived(data.tenant.permissions.includes('customers.write'));
	const canInvite = $derived(data.tenant.permissions.includes('members.manage'));
</script>

<svelte:head>
	<title>{pageTitle(data.tenant.name)}</title>
</svelte:head>

<PageHeader
	title="Olá, {data.me.name}"
	description="{data.tenant.name} · {ROLE_LABEL[data.tenant.role]}"
/>

{#snippet start()}
	<div class="flex flex-wrap justify-center gap-3">
		{#if canBudget}
			<Button variant="primary" href={resolve('/(app)/t/[slug=slug]/orcamentos/novo', { slug })}>
				Novo orçamento
			</Button>
		{/if}
		{#if canAddCustomer}
			<Button href={resolve('/(app)/t/[slug=slug]/clientes/novo', { slug })}>
				Cadastrar cliente
			</Button>
		{/if}
		{#if canInvite}
			<Button href={resolve('/(app)/t/[slug=slug]/membros', { slug })}>Convidar pessoas</Button>
		{/if}
	</div>
{/snippet}

<EmptyState
	icon={Buildings}
	level={2}
	title="Sua empresa está pronta"
	description="Clientes, catálogo e orçamentos estão no menu. As propostas chegam em seguida."
	action={canBudget || canAddCustomer || canInvite ? start : undefined}
/>
