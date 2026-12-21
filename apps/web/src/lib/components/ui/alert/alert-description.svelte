<!-- Sem opacidade: o par de cores do alerta já foi medido com 4,5:1 e opacidade o reduziria. -->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, children, ...rest }: HTMLAttributes<HTMLElement> = $props();
</script>

<div class={cn(className)} {...rest}>{@render children?.()}</div>
