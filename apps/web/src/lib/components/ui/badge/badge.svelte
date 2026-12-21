<!-- Etiqueta curta (ex.: "Exemplo", "Novo"). Tons de estado com contraste verificado. -->
<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils/cn.js';
	import { badgeVariants, type BadgeVariant } from './variants.js';

	let {
		variant,
		class: className,
		children,
		...rest
	}: HTMLAttributes<HTMLSpanElement> & { variant?: BadgeVariant } = $props();
</script>

<span class={cn(badgeVariants({ variant }), className)} {...rest}>{@render children?.()}</span>
