<script lang="ts">
	import Buildings from 'phosphor-svelte/lib/Buildings';
	import CaretRight from 'phosphor-svelte/lib/CaretRight';
	import { resolve } from '$app/paths';
	import PageHeader from '#lib/components/layout/PageHeader.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { EmptyState } from '#lib/components/ui/empty-state/index.js';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import { ROLE_LABEL } from '#lib/features/tenants/roles.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const tenants = $derived(data.me.tenants);
</script>

<svelte:head>
	<title>{pageTitle('Suas empresas')}</title>
</svelte:head>

{#snippet create()}
	<Button href={resolve('/(app)/empresas/nova')} variant="primary">Criar empresa</Button>
{/snippet}

<PageHeader title="Suas empresas" actions={tenants.length ? create : undefined} />

{#if tenants.length}
	<!-- Sem carregar ao passar o mouse: a API guardaria a empresa como a última aberta. -->
	<ul
		data-sveltekit-preload-data="false"
		class="divide-y divide-line overflow-hidden rounded-lg border border-line bg-surface"
	>
		{#each tenants as tenant (tenant.slug)}
			<li>
				<a
					href={resolve('/(app)/t/[slug=slug]', { slug: tenant.slug })}
					class="flex items-center gap-3 px-4 py-3 text-sm -outline-offset-2 hover:bg-selected"
				>
					<span class="min-w-0 flex-1 truncate font-medium">{tenant.name}</span>
					<span class="text-fg-muted">{ROLE_LABEL[tenant.role]}</span>
					<Icon icon={CaretRight} size="sm" class="text-fg-muted" />
				</a>
			</li>
		{/each}
	</ul>
{:else}
	<EmptyState
		icon={Buildings}
		level={2}
		title="Você ainda não participa de nenhuma empresa"
		description="Crie a sua para começar. Quem cria a empresa vira Dono dela."
		action={create}
	/>
{/if}
