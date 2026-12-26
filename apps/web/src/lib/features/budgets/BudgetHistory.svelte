<!-- Quem mudou o quê, do mais novo para o mais antigo. Todos da empresa veem. -->
<script lang="ts">
	import type { components } from '#lib/api/schema.js';
	import { Pagination } from '#lib/components/ui/pagination/index.js';
	import { formatDateTime } from '#lib/utils/format.js';
	import { describeEvent } from './budget.js';

	let {
		history,
		href
	}: {
		history: components['schemas']['Page_HistoryEvent'];
		/** Endereço de uma página do histórico. */
		href: (page: number) => string;
	} = $props();

	const pages = $derived(Math.ceil(history.total / history.page_size));
</script>

<section aria-labelledby="historico" class="flex max-w-3xl flex-col gap-3">
	<h2 id="historico" class="font-semibold">Histórico</h2>
	<ol class="flex flex-col gap-3 text-sm">
		<!-- Pela posição: o histórico só cresce, e nada nele tem estado. -->
		{#each history.items as event, position (position)}
			<li class="flex flex-col gap-0.5">
				<p class="wrap-anywhere">{describeEvent(event)}</p>
				<time datetime={event.at} class="text-xs text-fg-muted tabular-nums">
					{formatDateTime(event.at)}
				</time>
			</li>
		{/each}
	</ol>
	{#if pages > 1}
		<Pagination page={history.page} total={pages} label="Páginas do histórico" {href} />
	{/if}
</section>
