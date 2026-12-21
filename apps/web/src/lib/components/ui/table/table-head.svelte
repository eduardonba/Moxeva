<!-- Cabeçalho de coluna: sempre scope="col". numeric alinha à direita. -->
<script lang="ts">
	import type { HTMLThAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let {
		numeric = false,
		class: className,
		children,
		...rest
	}: HTMLThAttributes & { numeric?: boolean } = $props();
</script>

<th
	scope="col"
	class={cn(
		'h-9 px-3 text-left align-middle text-xs font-medium whitespace-nowrap text-fg-muted',
		numeric && 'text-right',
		className
	)}
	{...rest}
>
	{@render children?.()}
</th>
