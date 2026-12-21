<!-- Título da página (h1, cortado com reticências; texto completo no title), descrição e ações. -->
<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, description, actions }: { title: string; description?: string; actions?: Snippet } =
		$props();
</script>

<div class="flex min-w-0 flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
	<div class="flex min-w-0 flex-col gap-1">
		<h1 class="truncate text-xl font-semibold tracking-tight text-fg" {title}>{title}</h1>
		{#if description}<p class="text-sm text-fg-muted">{description}</p>{/if}
	</div>
	{#if actions}<div class="flex shrink-0 items-center gap-2">{@render actions()}</div>{/if}
</div>
