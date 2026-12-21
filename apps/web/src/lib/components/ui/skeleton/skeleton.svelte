<!-- Espaço reservado durante o carregamento. Escondido do leitor de tela; pulsa só sem movimento reduzido. -->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';

	let { class: className, ...rest }: HTMLAttributes<HTMLDivElement> = $props();
</script>

<div
	aria-hidden="true"
	class={cn('rounded-md bg-line motion-safe:animate-pulse', className)}
	{...rest}
></div>
