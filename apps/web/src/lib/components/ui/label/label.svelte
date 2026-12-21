<!-- Rótulo de campo (bits-ui Label, padrão shadcn-svelte). -->
<script lang="ts">
	import { Label as LabelPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let { ref = $bindable(null), class: className, ...rest }: LabelPrimitive.RootProps = $props();
</script>

<LabelPrimitive.Root
	bind:ref
	class={cn('text-sm font-medium text-fg select-none', className)}
	{...rest}
/>
