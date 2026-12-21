<!-- Célula. numeric: valor alinhado à direita com algarismos de largura fixa. -->
<script lang="ts">
	import type { HTMLTdAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let {
		numeric = false,
		class: className,
		children,
		...rest
	}: HTMLTdAttributes & { numeric?: boolean } = $props();
</script>

<td
	class={cn('px-3 py-2.5 align-middle text-fg', numeric && 'text-right tabular-nums', className)}
	{...rest}
>
	{@render children?.()}
</td>
