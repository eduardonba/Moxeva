<!--
  Rótulo de campo (padrão shadcn-svelte). É um `<label>` comum: o da bits-ui só acrescenta não
  selecionar o texto no clique duplo, que `select-none` já faz, e pesava 3,5 KB em toda página
  com formulário.
-->
<script lang="ts">
	import type { HTMLLabelAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...rest
	}: WithElementRef<HTMLLabelAttributes, HTMLLabelElement> = $props();
</script>

<label bind:this={ref} class={cn('text-sm font-medium text-fg select-none', className)} {...rest}>
	{@render children?.()}
</label>
