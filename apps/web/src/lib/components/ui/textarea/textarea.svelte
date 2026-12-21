<!-- Área de texto com o mesmo visual do Input. -->
<script lang="ts">
	import type { HTMLTextareaAttributes } from 'svelte/elements';
	import { fieldControlClass } from '#lib/components/ui/input/styles.js';
	import { cn, type WithElementRef } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		value = $bindable(),
		class: className,
		...rest
	}: WithElementRef<Omit<HTMLTextareaAttributes, 'value'>> & { value?: string | null } = $props();
</script>

<textarea
	bind:this={ref}
	bind:value
	class={cn(fieldControlClass, 'min-h-20 py-2', className)}
	{...rest}></textarea>
