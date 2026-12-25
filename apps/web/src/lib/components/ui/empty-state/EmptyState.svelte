<!-- Estado vazio: ícone, título, descrição e, se houver, a próxima ação. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Icon, type IconComponent } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';

	let {
		icon,
		title,
		description,
		level = 3,
		action,
		class: className
	}: {
		icon: IconComponent;
		title: string;
		description: string;
		/** Nível do título: 2 quando vem logo depois do título da página. */
		level?: 2 | 3;
		action?: Snippet;
		class?: string;
	} = $props();
</script>

<div
	class={cn(
		'flex flex-col items-center gap-3 rounded-lg border border-dashed border-line px-6 py-12 text-center',
		className
	)}
>
	<span class="flex size-10 items-center justify-center rounded-full bg-selected text-on-selected">
		<Icon {icon} size="md" />
	</span>
	<div class="flex w-full max-w-sm flex-col gap-1 break-words">
		<svelte:element this={`h${level}`} class="text-sm font-semibold text-fg">
			{title}
		</svelte:element>
		<p class="text-sm text-fg-muted">{description}</p>
	</div>
	{#if action}<div class="mt-1">{@render action()}</div>{/if}
</div>
