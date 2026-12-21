<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import CaretDown from 'phosphor-svelte/lib/CaretDown';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { fieldControlClass } from '#lib/components/ui/input/styles.js';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...rest
	}: SelectPrimitive.TriggerProps = $props();
</script>

<SelectPrimitive.Trigger
	bind:ref
	class={cn(
		fieldControlClass,
		'flex h-9 items-center justify-between gap-2 text-left data-placeholder:text-fg-subtle',
		className
	)}
	{...rest}
>
	<span class="truncate">{@render children?.()}</span>
	<Icon icon={CaretDown} size="sm" class="text-fg-muted" />
</SelectPrimitive.Trigger>
