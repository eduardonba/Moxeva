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
	import { StatusPill } from '#lib/components/ui/status-pill/index.js';
	import { pageTitle } from '#lib/config/brand.js';
	import FormAlert from '#lib/features/auth/FormAlert.svelte';
	import BudgetEditor from '#lib/features/budgets/BudgetEditor.svelte';
	import BudgetHistory from '#lib/features/budgets/BudgetHistory.svelte';
	import { budgetDraft } from '#lib/features/budgets/editor.svelte.js';
	import BudgetView from '#lib/features/budgets/BudgetView.svelte';
	import BudgetProposals from '#lib/features/proposals/BudgetProposals.svelte';
	import { describeApproval } from '#lib/features/proposals/proposal.js';
	import { NO_PROPOSAL_LABEL } from '#lib/features/proposals/status.js';
	import ArchiveActions from '#lib/features/records/ArchiveActions.svelte';
	import DeleteQuestion from '#lib/features/records/DeleteQuestion.svelte';
	import { announce } from '#lib/utils/announce.js';
	import type { PageProps } from './$types';

	let { data, form: result }: PageProps = $props();

	const budget = $derived(data.budget);
	const slug = $derived(data.tenant.slug);
	const canWrite = $derived(data.tenant.permissions.includes('budgets.write'));
	const canPropose = $derived(data.tenant.permissions.includes('proposals.write'));
	const proposalHref = (id: string) =>
		resolve('/(app)/t/[slug=slug]/propostas/[id=uuid]', { slug, id });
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

	const blocked = $derived.by(() => {
		if (!budget.proposals.length) return undefined;
		return budget.proposals.every(({ state }) => state === 'draft')
			? 'Exclua o rascunho da proposta antes.'
			: 'Este orçamento tem proposta, então só pode ser arquivado.';
	});

	// O editor só funciona com JavaScript. Até ele carregar, a página mostra o orçamento para ler.
	let mounted = $state(false);
	onMount(() => {
		mounted = true;
	});

	let dirty = $state(false);
	// Aprovado com o editor aberto, o que foi digitado continua na tela até a pessoa pedir para ver o
	// que o cliente aprovou.
	const editing = $derived(canWrite && mounted && (!budget.locked || dirty));
	/** O orçamento em que a pessoa já descartou a cópia. */
	let discarded = $state<string>();
	/** Aprovado, o orçamento não abre no editor, e o que ficou por salvar na aba não apareceria. */
	const leftover = $derived.by(() => {
		if (!canWrite || !mounted || editing || !budget.locked || discarded === budget.id)
			return undefined;
		const copy = budgetDraft(budget.id, data.me.email);
		return copy.read() && copy;
	});
	function discard() {
		leftover?.clear();
		discarded = budget.id;
		heading?.focus();
	}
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
		<ArchiveActions archived={budget.archived} {blocked} {...deletion} {onresult} />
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
<div class="flex flex-wrap items-center gap-3 text-sm">
	{#if budget.state === 'none'}
		<span class="text-xs text-fg-muted">{NO_PROPOSAL_LABEL}</span>
	{:else}
		<StatusPill status={budget.state} />
	{/if}
	{#if budget.archived}<Badge>Arquivado</Badge>{/if}
	{#if budget.items.length}
		<!-- `reload`: é um arquivo, e não uma página do site. Com mudanças por salvar, vai em outra aba,
		     que fecha sozinha: nesta, o navegador perguntaria se a pessoa quer sair sem salvar. -->
		<Button
			href="{budgetHref}/pdf"
			size="sm"
			class="ms-auto"
			data-sveltekit-reload
			target={dirty ? '_blank' : undefined}
			aria-describedby={dirty ? 'pdf-salvo' : undefined}
		>
			Baixar PDF
		</Button>
		{#if dirty}
			<p id="pdf-salvo" class="basis-full text-right text-xs text-fg-muted">
				O PDF traz a última versão salva.
			</p>
		{/if}
	{/if}
</div>

{#if editing}
	{#key budget.id}
		<BudgetEditor
			{budget}
			{slug}
			owner={data.me.email}
			{signInHref}
			bind:dirty
			onsaved={() => void invalidateAll()}
			onreview={() => invalidateAll()}
		/>
	{/key}
{:else}
	{#if budget.locked && data.approval}
		<Alert.Root variant="info">
			<Alert.Description>
				{describeApproval(data.approval)} Para mudar algo, duplique o orçamento.
			</Alert.Description>
		</Alert.Root>
	{:else if canWrite}
		<noscript>
			<Alert.Root variant="warning">
				<Alert.Description>Para editar, o navegador precisa de JavaScript.</Alert.Description>
			</Alert.Root>
		</noscript>
	{/if}
	{#if leftover}
		<Alert.Root variant="warning">
			<Alert.Description>
				Esta aba ainda guarda mudanças que você não salvou. O orçamento foi aprovado, e elas não
				podem mais entrar nele.
			</Alert.Description>
			<Button size="sm" class="mt-2 self-start" onclick={discard}>Descartar</Button>
		</Alert.Root>
	{/if}
	<BudgetView {budget} {customerHref} />
{/if}

<BudgetProposals {budget} href={proposalHref} canWrite={canPropose} {dirty} {onresult} />

<BudgetHistory history={data.history} href={(page: number) => `${budgetHref}?pagina=${page}`} />
