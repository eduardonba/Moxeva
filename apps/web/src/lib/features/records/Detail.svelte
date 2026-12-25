<!-- Um dado de um cadastro, dentro de um <dl>. As quebras de linha do texto aparecem. -->
<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		label,
		class: className,
		children
	}: { label: string; class?: string; children: Snippet } = $props();
</script>

<div class={['flex min-w-0 flex-col gap-0.5', className]}>
	<dt class="text-fg-muted">{label}</dt>
	<dd class="break-words whitespace-pre-line">{@render children()}</dd>
</div>
