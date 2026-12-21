<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		sideOffset = 4,
		children,
		...rest
	}: SelectPrimitive.ContentProps = $props();
</script>

<SelectPrimitive.Portal>
	<SelectPrimitive.Content
		bind:ref
		{sideOffset}
		class={cn(
			'z-50 max-h-(--bits-select-content-available-height) min-w-(--bits-select-anchor-width) overflow-hidden rounded-md border border-line bg-surface-raised p-1 text-fg shadow-popover',
			className
		)}
		{...rest}
	>
		<SelectPrimitive.Viewport>
			{@render children?.()}
		</SelectPrimitive.Viewport>
	</SelectPrimitive.Content>
</SelectPrimitive.Portal>
