<!--
  Tabela dentro de uma área que rola. Com altura máxima em `containerClass`, o cabeçalho fica fixo.
  Só quando há o que rolar a área vira parada de teclado, com o nome da legenda.
-->
<script lang="ts">
	import type { HTMLTableAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';
	import { setCaptionId } from './context.js';

	let {
		class: className,
		containerClass,
		children,
		...rest
	}: HTMLTableAttributes & { containerClass?: string } = $props();

	const captionId = $props.id();
	setCaptionId(captionId);

	let scrollable = $state(false);

	function watchOverflow(node: HTMLElement) {
		const observer = new ResizeObserver(() => {
			scrollable = node.scrollWidth > node.clientWidth || node.scrollHeight > node.clientHeight;
		});
		observer.observe(node);
		observer.observe(node.firstElementChild!);
		return () => observer.disconnect();
	}
</script>

<!-- Área que rola precisa receber foco para rolar pelo teclado. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
	role={scrollable ? 'region' : undefined}
	tabindex={scrollable ? 0 : undefined}
	aria-labelledby={scrollable ? captionId : undefined}
	class={cn('relative isolate w-full overflow-auto rounded-lg border border-line', containerClass)}
	{@attach watchOverflow}
>
	<table class={cn('w-full caption-bottom border-collapse text-sm', className)} {...rest}>
		{@render children?.()}
	</table>
</div>
