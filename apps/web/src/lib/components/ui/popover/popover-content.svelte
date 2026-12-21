<script lang="ts">
	import { Popover as PopoverPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		sideOffset = 4,
		align = 'center',
		...rest
	}: PopoverPrimitive.ContentProps = $props();
</script>

<PopoverPrimitive.Portal>
	<PopoverPrimitive.Content
		bind:ref
		{sideOffset}
		{align}
		class={cn(
			'z-50 w-72 rounded-lg border border-line bg-surface-raised p-4 text-sm text-fg shadow-popover data-[state=open]:animate-fade-in',
			className
		)}
		{...rest}
	/>
</PopoverPrimitive.Portal>
