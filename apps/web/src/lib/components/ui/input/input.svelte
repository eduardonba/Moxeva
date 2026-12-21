<!-- Campo de texto (padrão shadcn-svelte, restilizado com os tokens). -->
<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils/cn.js';
	import { fieldControlClass } from './styles.js';

	let {
		ref = $bindable(null),
		value = $bindable(),
		type = 'text',
		class: className,
		...rest
	}: WithElementRef<Omit<HTMLInputAttributes, 'value'>> & {
		value?: string | number | null;
	} = $props();
</script>

<input
	bind:this={ref}
	bind:value
	{type}
	class={cn(fieldControlClass, 'h-9', className)}
	{...rest}
/>
