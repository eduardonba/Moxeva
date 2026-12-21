<script lang="ts">
	import { Dialog as DialogPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils/cn.js';

	let { ref = $bindable(null), class: className, ...rest }: DialogPrimitive.TitleProps = $props();
</script>

<DialogPrimitive.Title
	bind:ref
	class={cn('text-base font-semibold text-fg', className)}
	{...rest}
/>
