<!--
  Dica curta. Abre no hover e no foco do teclado (bits-ui). O bits-ui 2.24 liga o gatilho
  por aria-describedby mas não marca o conteúdo: role="tooltip" é posto aqui.
-->
<script lang="ts">
	import { Tooltip as TooltipPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		sideOffset = 4,
		...rest
	}: TooltipPrimitive.ContentProps = $props();
</script>

<TooltipPrimitive.Portal>
	<TooltipPrimitive.Content
		bind:ref
		{sideOffset}
		role="tooltip"
		class={cn(
			'z-50 max-w-xs rounded-md border border-line bg-surface-raised px-2 py-1 text-xs text-fg shadow-popover data-[state=delayed-open]:animate-fade-in',
			className
		)}
		{...rest}
	/>
</TooltipPrimitive.Portal>
