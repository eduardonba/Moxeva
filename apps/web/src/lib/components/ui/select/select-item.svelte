<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import Check from 'phosphor-svelte/lib/Check';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		value,
		label,
		children: childrenProp,
		...rest
	}: SelectPrimitive.ItemProps = $props();
</script>

<SelectPrimitive.Item
	bind:ref
	{value}
	{label}
	class={cn(
		'flex cursor-default items-center justify-between gap-2 rounded-sm px-2 py-1.5 text-sm outline-none select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-selected data-highlighted:text-on-selected',
		className
	)}
	{...rest}
>
	{#snippet children({ selected, highlighted })}
		<span class="truncate">
			{#if childrenProp}{@render childrenProp({ selected, highlighted })}{:else}{label ??
					value}{/if}
		</span>
		{#if selected}<Icon icon={Check} size="sm" />{/if}
	{/snippet}
</SelectPrimitive.Item>
