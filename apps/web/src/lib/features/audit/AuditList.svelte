<!-- O que foi feito na empresa, do mais novo para o mais antigo, 25 de cada vez. -->
<script lang="ts">
	import ClockCounterClockwise from 'phosphor-svelte/lib/ClockCounterClockwise';
	import MagnifyingGlass from 'phosphor-svelte/lib/MagnifyingGlass';
	import { Button } from '#lib/components/ui/button/index.js';
	import { EmptyState } from '#lib/components/ui/empty-state/index.js';
	import { formatDateTime } from '#lib/utils/format.js';
	import { describeAudit, type AuditPage } from './audit.js';
	import { auditHref, type AuditQuery } from './audit-query.js';

	let {
		audit,
		query,
		address,
		slug
	}: {
		audit: AuditPage;
		/** O que está aplicado. */
		query: AuditQuery;
		/** Endereço da auditoria, já resolvido (resolve() de $app/paths). */
		address: string;
		slug: string;
	} = $props();

	const chosen = $derived(Object.values(query).some(Boolean));
	const count = $derived(audit.items.length);
</script>

<!-- Sempre na página, para o leitor de tela contar o resultado de cada filtro. -->
<p role="status" class="text-sm text-fg-muted tabular-nums">
	{count === 1 ? '1 registro' : `${count} registros`} nesta página
</p>

{#if count}
	<ol class="flex max-w-3xl flex-col gap-3 text-sm">
		{#each audit.items as entry (entry.id)}
			<li class="flex flex-col gap-0.5">
				<p class="wrap-anywhere">
					{#each describeAudit(entry, slug) as part, position (position)}
						<!-- eslint-disable svelte/no-navigation-without-resolve -- href já vem resolvido -->
						{#if part.href}<a href={part.href} class="font-medium underline underline-offset-2">
								{part.text}
							</a>{:else}{part.text}{/if}
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					{/each}
				</p>
				<time datetime={entry.at} class="text-xs text-fg-muted tabular-nums">
					{formatDateTime(entry.at)}
				</time>
			</li>
		{/each}
	</ol>
{:else if chosen}
	<EmptyState
		icon={MagnifyingGlass}
		level={2}
		title="Nenhum resultado"
		description="Nada corresponde aos filtros escolhidos."
	/>
{:else}
	<EmptyState
		icon={ClockCounterClockwise}
		level={2}
		title="Nada aconteceu ainda"
		description="O que a equipe fizer na empresa aparece aqui."
	/>
{/if}

{#if audit.next || query.before}
	<nav aria-label="Páginas da auditoria" class="flex flex-wrap gap-3">
		{#if query.before}
			<Button href={auditHref(address, { ...query, before: undefined })}>
				Voltar às mais recentes
			</Button>
		{/if}
		{#if audit.next}
			<Button href={auditHref(address, { ...query, before: audit.next })}>Mais antigas</Button>
		{/if}
	</nav>
{/if}
