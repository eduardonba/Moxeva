<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLElement> = $props();
</script>

<h3 class={cn('text-sm font-semibold text-fg', className)} {...rest}>{@render children?.()}</h3>
