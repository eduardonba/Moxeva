<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLElement> = $props();
</script>

<div class={cn('flex items-center gap-2 border-t border-line px-5 py-3', className)} {...rest}>
	{@render children?.()}
</div>
