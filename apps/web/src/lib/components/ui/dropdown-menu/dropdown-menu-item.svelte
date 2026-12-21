<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		variant = 'default',
		...rest
	}: DropdownMenuPrimitive.ItemProps & { variant?: 'default' | 'danger' } = $props();
</script>

<DropdownMenuPrimitive.Item
	bind:ref
	class={cn(
		'flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm outline-none select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-selected data-highlighted:text-on-selected',
		variant === 'danger' &&
			'text-danger-fg data-highlighted:bg-danger-bg data-highlighted:text-danger-fg',
		className
	)}
	{...rest}
/>
