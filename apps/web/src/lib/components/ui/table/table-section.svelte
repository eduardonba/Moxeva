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
		// A linha de baixo é sombra interna: a borda da <tr> rolaria junto com o corpo.
		thead: 'sticky top-0 z-10 bg-bg [&_th]:inset-shadow-[0_-1px_0_var(--border)] [&_tr]:border-0',
		tbody: '[&_tr:last-child]:border-0',
		tfoot: 'border-t border-line bg-bg font-medium'
	} as const;
</script>

<svelte:element this={as} class={cn(STYLE[as], className)} {...rest}>
	{@render children?.()}
</svelte:element>
