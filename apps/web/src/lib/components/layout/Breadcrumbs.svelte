<!-- Trilha de navegação. O último item é a página atual (aria-current). -->
<script lang="ts">
	import CaretRight from 'phosphor-svelte/lib/CaretRight';
	import { Icon } from '#lib/components/ui/icon/index.js';

	let { items }: { items: { label: string; href?: string }[] } = $props();
</script>

<nav aria-label="Trilha">
	<ol class="flex min-w-0 items-center gap-1.5 text-sm text-fg-muted">
		{#each items as item, index (index)}
			<li class="flex min-w-0 items-center gap-1.5">
				{#if index === items.length - 1 || !item.href}
					<span
						class="truncate text-fg"
						aria-current={index === items.length - 1 ? 'page' : undefined}
					>
						{item.label}
					</span>
				{:else}
					<!-- eslint-disable svelte/no-navigation-without-resolve -- href vem resolvido do chamador -->
					<a href={item.href} class="truncate hover:text-fg">{item.label}</a>
					<!-- eslint-enable svelte/no-navigation-without-resolve -->
				{/if}
				{#if index < items.length - 1}<Icon
						icon={CaretRight}
						size="sm"
						class="text-fg-subtle"
					/>{/if}
			</li>
		{/each}
	</ol>
</nav>
