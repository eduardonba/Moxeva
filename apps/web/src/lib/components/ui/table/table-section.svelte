<!-- thead, tbody ou tfoot com o estilo do Moxeva. -->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let {
		as,
		class: className,
		children,
		...rest
	}: HTMLAttributes<HTMLTableSectionElement> & { as: 'thead' | 'tbody' | 'tfoot' } = $props();

	const STYLE = {
		thead: 'bg-bg [&_tr]:border-b [&_tr]:border-line',
		tbody: '[&_tr:last-child]:border-0',
		tfoot: 'border-t border-line bg-bg font-medium'
	} as const;
</script>

<svelte:element this={as} class={cn(STYLE[as], className)} {...rest}>
	{@render children?.()}
</svelte:element>
