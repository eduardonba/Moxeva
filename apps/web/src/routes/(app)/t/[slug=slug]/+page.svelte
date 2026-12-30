<!-- Início da empresa: o painel ou, numa empresa nova, os próximos passos. -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { PageHeader } from '#lib/components/layout/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import { periodHref, type Activity } from '#lib/features/dashboard/dashboard.js';
	import Indicators from '#lib/features/dashboard/Indicators.svelte';
	import NextSteps from '#lib/features/dashboard/NextSteps.svelte';
	import PeriodLinks from '#lib/features/dashboard/PeriodLinks.svelte';
	import RecentActivity from '#lib/features/dashboard/RecentActivity.svelte';
	import SentApprovedChart from '#lib/features/dashboard/SentApprovedChart.svelte';
	import { ROLE_LABEL } from '#lib/features/tenants/roles.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const slug = $derived(data.tenant.slug);
	const address = $derived(resolve('/(app)/t/[slug=slug]', { slug }));
	const newBudget = $derived(resolve('/(app)/t/[slug=slug]/orcamentos/novo', { slug }));
	const canBudget = $derived(data.tenant.permissions.includes('budgets.write'));
	const canAddCustomer = $derived(data.tenant.permissions.includes('customers.write'));
	const canInvite = $derived(data.tenant.permissions.includes('members.manage'));
	/** Empresa que nunca teve um orçamento. */
	const fresh = $derived(data.dashboard?.started === false);

	const activityHref = ({ proposal_id, budget_id }: Activity) =>
		proposal_id
			? resolve('/(app)/t/[slug=slug]/propostas/[id=uuid]', { slug, id: proposal_id })
			: resolve('/(app)/t/[slug=slug]/orcamentos/[id=uuid]', { slug, id: budget_id });
</script>

<svelte:head>
	<title>{pageTitle(data.tenant.name)}</title>
</svelte:head>

{#snippet add()}
	<Button variant="primary" href={newBudget}>Novo orçamento</Button>
{/snippet}

<PageHeader
	title="Olá, {data.me.name}"
	description="{data.tenant.name} · {ROLE_LABEL[data.tenant.role]}"
	actions={canBudget && !fresh ? add : undefined}
/>

{#if !data.dashboard}
	<Alert.Root variant="warning">
		<Alert.Title>Não foi possível carregar os números agora</Alert.Title>
		<Alert.Description>
			O resto do sistema continua funcionando.
			<!-- Recarrega de verdade: para o mesmo endereço, o SvelteKit não pediria nada de novo. -->
			<!-- eslint-disable svelte/no-navigation-without-resolve -->
			<a
				href={periodHref(address, data.period)}
				data-sveltekit-reload
				class="font-medium underline underline-offset-2"
			>
				Tentar de novo
			</a>
			<!-- eslint-enable svelte/no-navigation-without-resolve -->
		</Alert.Description>
	</Alert.Root>
{:else if fresh}
	<NextSteps
		hasCustomer={data.dashboard.customers > 0}
		canCustomer={canAddCustomer}
		{canBudget}
		newCustomer={resolve('/(app)/t/[slug=slug]/clientes/novo', { slug })}
		{newBudget}
	/>
	{#if canInvite}
		<p class="text-sm text-fg-muted">
			Mais gente vai usar o sistema?
			<a
				href={resolve('/(app)/t/[slug=slug]/membros', { slug })}
				class="font-medium text-link hover:underline"
			>
				Convidar pessoas
			</a>
		</p>
	{/if}
{:else}
	<div class="flex flex-col gap-3">
		<PeriodLinks {address} period={data.period} />
		<Indicators dashboard={data.dashboard} />
	</div>
	<SentApprovedChart points={data.dashboard.points} period={data.period} />
	<RecentActivity activities={data.dashboard.activities} href={activityHref} />
{/if}
