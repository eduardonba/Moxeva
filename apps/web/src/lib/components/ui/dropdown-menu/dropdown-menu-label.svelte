<!-- Título visual do menu. É um div comum: funciona dentro ou fora de um Group. -->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLDivElement> = $props();
</script>

<div class={cn('px-2 py-1.5 text-xs font-medium text-fg-muted', className)} {...rest}>
	{@render children?.()}
</div>
