<!-- Moldura de uma seção do catálogo. `sample`: a seção mostra dados de exemplo (rótulo visível). -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Badge } from '#lib/components/ui/badge/index.js';

	let {
		id,
		title,
		description,
		sample = false,
		children
	}: {
		id: string;
		title: string;
		description: string;
		sample?: boolean;
		children: Snippet;
	} = $props();
</script>

<section aria-labelledby={id} class="flex flex-col gap-5 border-t border-line pt-8">
	<header class="flex flex-col gap-1">
		<div class="flex items-center gap-2">
			<h2 {id} class="text-lg font-semibold tracking-tight text-fg">{title}</h2>
			{#if sample}<Badge>Exemplo</Badge>{/if}
		</div>
		<p class="text-sm text-fg-muted">{description}</p>
	</header>
	{@render children()}
</section>
