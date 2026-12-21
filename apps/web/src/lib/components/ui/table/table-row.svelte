<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLTableRowElement> = $props();
</script>

<tr
	class={cn(
		'border-b border-line transition-colors hover:bg-bg data-[state=selected]:bg-selected',
		className
	)}
	{...rest}
>
	{@render children?.()}
</tr>
