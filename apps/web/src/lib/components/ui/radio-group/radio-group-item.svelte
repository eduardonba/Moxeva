<script lang="ts">
	import { RadioGroup as RadioGroupPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		...rest
	}: Omit<RadioGroupPrimitive.ItemProps, 'children'> = $props();
</script>

<RadioGroupPrimitive.Item
	bind:ref
	class={cn(
		'inline-flex size-4 shrink-0 items-center justify-center rounded-full border border-line-input bg-surface transition-colors duration-(--duration-fast) disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-danger data-[state=checked]:border-action',
		className
	)}
	{...rest}
>
	{#snippet children({ checked })}
		{#if checked}<span class="size-2 rounded-full bg-action"></span>{/if}
	{/snippet}
</RadioGroupPrimitive.Item>
