<!-- Subgrupo dentro de uma seção do catálogo. -->
<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, children }: { title: string; children: Snippet } = $props();
</script>

<div class="flex flex-col gap-3">
	<h3 class="text-xs font-medium text-fg-subtle">{title}</h3>
	<div class="flex flex-wrap items-start gap-3">{@render children()}</div>
</div>
