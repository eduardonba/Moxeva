<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLElement> = $props();
</script>

<div class={cn('rounded-lg border border-line bg-surface text-fg', className)} {...rest}>
	{@render children?.()}
</div>
