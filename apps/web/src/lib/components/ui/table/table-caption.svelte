<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';
	import { getCaptionId } from './context.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLElement> = $props();
</script>

<caption id={getCaptionId()} class={cn('py-3 text-xs text-fg-muted', className)} {...rest}>
	{@render children?.()}
</caption>
