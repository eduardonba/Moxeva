<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLElement> = $props();
</script>

<caption class={cn('py-3 text-xs text-fg-muted', className)} {...rest}>
	{@render children?.()}
</caption>
