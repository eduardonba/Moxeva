<!-- Cartão das telas de conta: título (h1 e aba do navegador), texto de apoio, conteúdo e rodapé. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { pageTitle } from '#lib/config/brand.js';

	let {
		title,
		description,
		children,
		footer
	}: { title: string; description?: string; children?: Snippet; footer?: Snippet } = $props();
</script>

<svelte:head>
	<title>{pageTitle(title)}</title>
</svelte:head>

<div class="flex w-full max-w-sm flex-col gap-5">
	<div class="flex flex-col gap-6 rounded-lg border border-line bg-surface p-6 sm:p-8">
		<div class="flex flex-col gap-1.5">
			<h1 class="text-xl font-semibold tracking-tight break-words">{title}</h1>
			{#if description}<p class="text-sm break-words text-fg-muted">{description}</p>{/if}
		</div>
		{@render children?.()}
	</div>
	{#if footer}
		<div class="text-center text-sm text-fg-muted">{@render footer()}</div>
	{/if}
</div>
