<!-- Caixa de seleção (bits-ui Checkbox, padrão shadcn-svelte). -->
<script lang="ts">
	import { Checkbox as CheckboxPrimitive } from 'bits-ui';
	import Check from 'phosphor-svelte/lib/Check';
	import Minus from 'phosphor-svelte/lib/Minus';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		checked = $bindable(false),
		indeterminate = $bindable(false),
		class: className,
		...rest
	}: CheckboxPrimitive.RootProps = $props();
</script>

<CheckboxPrimitive.Root
	bind:ref
	bind:checked
	bind:indeterminate
	class={cn(
		'peer inline-flex size-4 shrink-0 items-center justify-center rounded-sm border border-line-input bg-surface text-on-action transition-colors duration-(--duration-fast) disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-danger data-[state=checked]:border-action data-[state=checked]:bg-action data-[state=indeterminate]:border-action data-[state=indeterminate]:bg-action',
		className
	)}
	{...rest}
>
	{#snippet children({ checked, indeterminate })}
		{#if indeterminate}
			<Icon icon={Minus} size="sm" weight="regular" class="size-3" />
		{:else if checked}
			<Icon icon={Check} size="sm" weight="regular" class="size-3" />
		{/if}
	{/snippet}
</CheckboxPrimitive.Root>
