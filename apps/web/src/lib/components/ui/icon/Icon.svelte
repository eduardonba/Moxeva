<!--
  Único ponto de uso dos ícones Phosphor. Tamanhos e peso padronizados (design, seção 4.7).
  Sem label o ícone é decorativo (aria-hidden); com label vira uma imagem com nome.
-->
<script lang="ts">
	import { cn } from '#lib/utils/cn.js';
	import type { IconComponent as IconType } from './types.js';

	let {
		icon: IconComponent,
		size = 'md',
		weight = 'regular',
		label,
		class: className
	}: {
		icon: IconType;
		size?: 'sm' | 'md' | 'lg';
		weight?: 'regular' | 'fill';
		label?: string;
		class?: string;
	} = $props();

	const PIXELS = { sm: 16, md: 20, lg: 24 } as const;
	const a11y = $derived(
		label ? { role: 'img' as const, 'aria-label': label } : { 'aria-hidden': 'true' as const }
	);
</script>

<IconComponent size={PIXELS[size]} {weight} class={cn('shrink-0', className)} {...a11y} />
