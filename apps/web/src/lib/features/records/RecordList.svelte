<!--
  Resultado de uma lista de cadastros: quantos são, a tabela (`children`) e as páginas. Vazia, diz
  por quê: ainda não há nenhum, ou nada passa pela busca e pelos filtros.
-->
<script lang="ts" generics="Item">
	import MagnifyingGlass from 'phosphor-svelte/lib/MagnifyingGlass';
	import type { Snippet } from 'svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { EmptyState } from '#lib/components/ui/empty-state/index.js';
	import type { IconComponent } from '#lib/components/ui/icon/index.js';
	import { Pagination } from '#lib/components/ui/pagination/index.js';
	import { clearedHref, listHref, type ListFilter } from './list-query.js';

	let {
		records,
		query,
		address,
		noun,
		empty,
		children
	}: {
		records: { items: Item[]; page: number; page_size: number; total: number };
		/** O que está aplicado. */
		query: ListFilter;
		/** Endereço da lista, já resolvido (resolve() de $app/paths). */
		address: string;
		noun: { one: string; many: string };
		empty: { icon: IconComponent; title: string; description: string; action?: Snippet };
		children: Snippet<[Item[]]>;
	} = $props();

	const pages = $derived(Math.ceil(records.total / records.page_size));
	const filtered = $derived(Boolean(query.q || query.kind || query.state || query.archived));
	const nothing = $derived(
		query.q ? `Nada corresponde a “${query.q}”.` : 'Nada corresponde aos filtros escolhidos.'
	);
	const count = $derived(
		`${records.total.toLocaleString('pt-BR')} ${records.total === 1 ? noun.one : noun.many}`
	);
</script>

<!-- Sempre na página, para o leitor de tela contar o resultado de cada busca. -->
<p role="status" class="text-sm text-fg-muted tabular-nums">{count}</p>

{#if records.total > 0}
	{@render children(records.items)}
{:else if filtered}
	<EmptyState
		icon={MagnifyingGlass}
		level={2}
		title="Nenhum resultado"
		description={nothing}
		action={clear}
	/>
{:else}
	<EmptyState {...empty} level={2} />
{/if}

{#if pages > 1}
	<Pagination
		page={records.page}
		total={pages}
		label="Páginas de {noun.many}"
		href={(page: number) => listHref(address, query, page)}
	/>
{/if}

{#snippet clear()}
	<Button href={clearedHref(address, query)}>Limpar a busca</Button>
{/snippet}
