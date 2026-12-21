<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		sideOffset = 4,
		...rest
	}: DropdownMenuPrimitive.ContentProps = $props();
</script>

<DropdownMenuPrimitive.Portal>
	<DropdownMenuPrimitive.Content
		bind:ref
		{sideOffset}
		class={cn(
			'z-50 min-w-40 rounded-lg border border-line bg-surface-raised p-1 text-fg shadow-popover outline-none data-[state=open]:animate-fade-in',
			className
		)}
		{...rest}
	/>
</DropdownMenuPrimitive.Portal>
