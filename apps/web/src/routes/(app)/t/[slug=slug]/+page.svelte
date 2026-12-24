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

	const canUpdate = $derived(data.tenant.permissions.includes('tenant.update'));
</script>

<svelte:head>
	<title>{pageTitle(data.tenant.name)}</title>
</svelte:head>

<PageHeader
	title="Olá, {data.me.name}"
	description="{data.tenant.name} · {ROLE_LABEL[data.tenant.role]}"
/>

{#snippet settings()}
	<Button href={resolve('/(app)/t/[slug=slug]/configuracoes', { slug: data.tenant.slug })}>
		Ver configurações
	</Button>
{/snippet}

<EmptyState
	icon={Buildings}
	level={2}
	title="Sua empresa está pronta"
	description="Clientes, orçamentos e propostas vão aparecer aqui conforme ficarem prontos."
	action={canUpdate ? settings : undefined}
/>
