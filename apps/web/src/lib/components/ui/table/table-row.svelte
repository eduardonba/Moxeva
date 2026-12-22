<!--
  Linha. `selected` só destaca: para o leitor de tela, quem informa a seleção é a caixa de
  seleção da própria linha (aria-selected não vale em tabela comum).
-->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let {
		selected = false,
		class: className,
		children,
		...rest
	}: HTMLAttributes<HTMLTableRowElement> & { selected?: boolean } = $props();
</script>

<tr
	data-state={selected ? 'selected' : undefined}
	class={cn(
		'border-b border-line transition-colors duration-(--duration-fast) hover:bg-bg data-[state=selected]:bg-selected',
		className
	)}
	{...rest}
>
	{@render children?.()}
</tr>
