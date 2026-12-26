<!-- Um orçamento. Quem pode mudar edita aqui mesmo; os outros só leem. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import type { ActionResult } from '$app/forms';
	import { invalidateAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { Breadcrumbs, PageHeader } from '#lib/components/layout/index.js';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import BudgetEditor from '#lib/features/budgets/BudgetEditor.svelte';
	import BudgetHistory from '#lib/features/budgets/BudgetHistory.svelte';
	import BudgetView from '#lib/features/budgets/BudgetView.svelte';
	import ArchiveActions from '#lib/features/records/ArchiveActions.svelte';
	import DeleteQuestion from '#lib/features/records/DeleteQuestion.svelte';
	import { announce } from '#lib/utils/announce.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	const budget = $derived(data.budget);
	const slug = $derived(data.tenant.slug);
	const canWrite = $derived(data.tenant.permissions.includes('budgets.write'));
	const budgetHref = $derived(
		resolve('/(app)/t/[slug=slug]/orcamentos/[id=uuid]', { slug, id: budget.id })
	);
	const customerHref = $derived(
		resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]', { slug, id: budget.customer.id })
	);
	const signInHref = $derived(
		`${resolve('/(auth)/entrar')}?voltar=${encodeURIComponent(budgetHref)}`
	);

	const deletion = $derived({
		name: `o orçamento ${budget.number}`,
		warning: `Os itens vão junto, o número ${budget.number} não será usado de novo, e não dá para desfazer. Para só tirar da lista, arquive.`,
		confirmLabel: 'Excluir orçamento'
	});

	// O editor só funciona com JavaScript. Até ele carregar, a página mostra o orçamento para ler.
	let mounted = $state(false);
	onMount(() => {
		mounted = true;
	});

	let dirty = $state(false);
	let heading = $state<HTMLElement>();
	const onresult = (outcome: ActionResult) => announce(outcome, heading);
</script>

<svelte:head>
	<title>{pageTitle(`${data.tenant.name}: orçamento ${budget.number}`)}</title>
</svelte:head>

{#snippet actions()}
	<div class="flex flex-wrap items-center gap-2">
		<ActionForm action="?/duplicar" {onresult}>
			{#snippet children(pending)}
				<Button
					type="submit"
					loading={pending}
					disabled={dirty}
					aria-describedby={dirty ? 'salvar-antes' : undefined}
				>
					Duplicar
				</Button>
			{/snippet}
		</ActionForm>
		<ArchiveActions archived={budget.archived} inUse={false} {...deletion} {onresult} />
		{#if dirty}
			<p id="salvar-antes" class="basis-full text-xs text-fg-muted">Salve antes de duplicar.</p>
		{/if}
	</div>
{/snippet}

<Breadcrumbs
	items={[
		{ label: 'Orçamentos', href: resolve('/(app)/t/[slug=slug]/orcamentos', { slug }) },
		{ label: `Nº ${budget.number}` }
	]}
/>
<PageHeader
	bind:heading
	title="Orçamento {budget.number}"
	actions={canWrite ? actions : undefined}
/>
<FormAlert message={result && 'notice' in result ? result.notice : undefined} />
{#if result && 'confirming' in result}
	<DeleteQuestion {...deletion} cancelHref={budgetHref} {onresult} />
{/if}
{#if budget.archived}<Badge class="self-start">Arquivado</Badge>{/if}

{#if canWrite && mounted}
	{#key budget.id}
		<BudgetEditor
			{budget}
			{slug}
			owner={data.me.email}
			{signInHref}
			bind:dirty
			onsaved={() => void invalidateAll()}
		/>
	{/key}
{:else}
	{#if canWrite}
		<noscript>
			<Alert.Root variant="warning">
				<Alert.Description>Para editar, o navegador precisa de JavaScript.</Alert.Description>
			</Alert.Root>
		</noscript>
	{/if}
	<BudgetView {budget} {customerHref} />
{/if}

<BudgetHistory history={data.history} href={(page: number) => `${budgetHref}?pagina=${page}`} />
