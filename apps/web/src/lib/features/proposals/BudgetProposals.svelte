<!-- As versões da proposta de um orçamento, da mais nova para a mais antiga, e como criar outra. -->
<script lang="ts">
	import type { ActionResult } from '$app/forms';
	import { ActionForm } from '#lib/components/ui/action-form/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { StatusPill } from '#lib/components/ui/status-pill/index.js';
	import type { BudgetDetails } from '#lib/features/budgets/budget.js';
	import { formatCurrency, formatDate } from '#lib/utils/format.js';

	let {
		budget,
		href,
		canWrite,
		dirty,
		onresult
	}: {
		budget: Pick<BudgetDetails, 'archived' | 'locked' | 'proposals'>;
		/** Endereço já resolvido (resolve() de $app/paths) de uma proposta. */
		href: (id: string) => string;
		canWrite: boolean;
		/** Se há mudanças por salvar no orçamento. */
		dirty: boolean;
		onresult: (result: ActionResult) => void;
	} = $props();

	const versions = $derived(budget.proposals.toSorted((a, b) => b.version - a.version));
	const draft = $derived(versions.find(({ state }) => state === 'draft'));
	const canCreate = $derived(canWrite && !budget.locked && !budget.archived);
</script>

<section aria-labelledby="propostas" class="flex max-w-3xl flex-col gap-3">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h2 id="propostas" class="font-semibold">Propostas</h2>
		{#if canWrite && draft}
			<Button href={href(draft.id)}>Abrir rascunho</Button>
		{:else if canCreate}
			<ActionForm action="?/proposta" class="flex flex-wrap items-center gap-3" {onresult}>
				{#snippet children(pending)}
					{#if dirty}
						<p id="salvar-antes-da-proposta" class="text-xs text-fg-muted">
							Salve antes de criar a proposta.
						</p>
					{/if}
					<Button
						type="submit"
						loading={pending}
						disabled={dirty}
						aria-describedby={dirty ? 'salvar-antes-da-proposta' : undefined}
					>
						{versions.length ? 'Criar nova versão' : 'Criar proposta'}
					</Button>
				{/snippet}
			</ActionForm>
		{/if}
	</div>
	{#if versions.length}
		<ul class="text-sm">
			{#each versions as { id, version, state, sent_at, total } (id)}
				<li
					class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-t border-line py-3"
				>
					<div class="flex flex-wrap items-baseline gap-x-4 gap-y-1">
						<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- vem resolvido -->
						<a href={href(id)} class="font-medium underline underline-offset-2">Versão {version}</a>
						<StatusPill status={state} />
						{#if sent_at}
							<span class="text-fg-muted tabular-nums">Enviada em {formatDate(sent_at)}</span>
						{/if}
					</div>
					{#if total !== null}
						<span class="wrap-anywhere tabular-nums">{formatCurrency(total)}</span>
					{/if}
				</li>
			{/each}
		</ul>
	{:else}
		<p class="text-sm text-fg-muted">Nenhuma proposta ainda.</p>
	{/if}
</section>
