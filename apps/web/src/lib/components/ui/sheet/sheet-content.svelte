<!-- Painel lateral sobre o Dialog do bits-ui: mesma acessibilidade (Esc, foco preso e devolvido). -->
<script lang="ts">
	import { Dialog as DialogPrimitive } from 'bits-ui';
	import X from 'phosphor-svelte/lib/X';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import DialogOverlay from '#lib/components/ui/dialog/dialog-overlay.svelte';
	import { cn } from '#lib/utils/cn.js';

	let {
		ref = $bindable(null),
		side = 'right',
		class: className,
		children,
		...rest
	}: DialogPrimitive.ContentProps & { side?: 'left' | 'right' } = $props();
</script>

<DialogPrimitive.Portal>
	<DialogOverlay />
	<DialogPrimitive.Content
		bind:ref
		class={cn(
			'fixed inset-y-0 z-50 flex w-72 max-w-[85vw] flex-col gap-4 border-line bg-surface-raised p-4 text-fg shadow-modal',
			side === 'left'
				? 'left-0 border-r data-[state=open]:animate-slide-in-left'
				: 'right-0 border-l data-[state=open]:animate-slide-in-right',
			className
		)}
		{...rest}
	>
		{@render children?.()}
		<DialogPrimitive.Close
			class="absolute top-3 right-3 inline-flex size-8 items-center justify-center rounded-md text-fg-muted hover:bg-selected hover:text-fg"
		>
			<Icon icon={X} size="sm" label="Fechar" />
		</DialogPrimitive.Close>
	</DialogPrimitive.Content>
</DialogPrimitive.Portal>
