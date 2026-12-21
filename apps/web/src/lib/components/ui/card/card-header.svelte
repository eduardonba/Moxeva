<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLElement> = $props();
</script>

<div class={cn('flex flex-col gap-1 p-5 pb-3', className)} {...rest}>{@render children?.()}</div>
