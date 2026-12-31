<script lang="ts">
	import Buildings from 'phosphor-svelte/lib/Buildings';
	import CaretRight from 'phosphor-svelte/lib/CaretRight';
	import type { ActionResult } from '$app/forms';
	import { resolve } from '$app/paths';
	import PageHeader from '#lib/components/layout/PageHeader.svelte';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { ConfirmForm } from '#lib/components/ui/confirm-form/index.js';
	import { EmptyState } from '#lib/components/ui/empty-state/index.js';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import { ROLE_LABEL } from '#lib/features/tenants/roles.js';
	import { announce } from '#lib/utils/announce.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	let heading = $state<HTMLElement>();

	const tenants = $derived(data.me.tenants);

	const onresult = (outcome: ActionResult) => announce(outcome, heading);
</script>

<svelte:head>
	<title>{pageTitle('Suas empresas')}</title>
</svelte:head>

{#snippet create()}
	<Button href={resolve('/(app)/empresas/nova')} variant="primary">Criar empresa</Button>
{/snippet}

<PageHeader title="Suas empresas" actions={tenants.length ? create : undefined} bind:heading />

<FormAlert message={result?.notice} />

{#if tenants.length}
	<!-- Sem carregar ao passar o mouse: a API guardaria a empresa como a última aberta. -->
	<ul
		data-sveltekit-preload-data="false"
		class="divide-y divide-line overflow-hidden rounded-lg border border-line bg-surface"
	>
		{#each tenants as tenant (tenant.slug)}
			<li class="flex items-center gap-1 pe-2">
				<a
					href={resolve('/(app)/t/[slug=slug]', { slug: tenant.slug })}
					class="flex min-w-0 flex-1 items-center gap-3 px-4 py-3 text-sm -outline-offset-2 hover:bg-selected"
				>
					<span class="flex min-w-0 flex-1 flex-col gap-0.5 sm:flex-row sm:items-center sm:gap-3">
						<span class="truncate font-medium sm:flex-1">{tenant.name}</span>
						{#if tenant.suspended}<Badge variant="warning" class="self-start">Suspensa</Badge>{/if}
						<span class="text-fg-muted">{ROLE_LABEL[tenant.role]}</span>
					</span>
					<Icon icon={CaretRight} size="sm" class="text-fg-muted" />
				</a>
				<ConfirmForm
					action="?/sair"
					fields={{ slug: tenant.slug }}
					label="Sair da empresa"
					accessibleLabel="Sair da empresa {tenant.name}"
					title="Sair de {tenant.name}?"
					description="Você perde o acesso agora, e só volta com um novo convite. Os convites que você enviou e ninguém aceitou são cancelados."
					confirmLabel="Sair da empresa"
					size="sm"
					variant="ghost"
					{onresult}
				/>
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
