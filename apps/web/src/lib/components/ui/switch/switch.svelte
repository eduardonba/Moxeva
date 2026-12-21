<!-- Interruptor (bits-ui Switch): role="switch" e aria-checked vêm do primitivo. -->
<script lang="ts">
	import { Switch as SwitchPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		checked = $bindable(false),
		class: className,
		...rest
	}: Omit<SwitchPrimitive.RootProps, 'children'> = $props();
</script>

<SwitchPrimitive.Root
	bind:ref
	bind:checked
	class={cn(
		'inline-flex h-5 w-9 shrink-0 items-center rounded-full border border-line-input bg-surface p-0.5 transition-colors duration-(--duration-fast) disabled:cursor-not-allowed disabled:opacity-50 data-[state=checked]:border-action data-[state=checked]:bg-action',
		className
	)}
	{...rest}
>
	<SwitchPrimitive.Thumb
		class="pointer-events-none block size-3.5 rounded-full bg-fg-muted transition-transform duration-(--duration-fast) data-[state=checked]:translate-x-4 data-[state=checked]:bg-on-action"
	/>
</SwitchPrimitive.Root>
