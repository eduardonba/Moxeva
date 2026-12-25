<!--
  Janela modal centrada. Esc fecha e o foco volta ao gatilho (bits-ui). Uma palavra comprida, como
  um e-mail, quebra em vez de alargar o conteúdo para fora da janela. Com `busy`, nada a fecha.
-->
<script lang="ts">
	import { Dialog as DialogPrimitive } from 'bits-ui';
	import X from 'phosphor-svelte/lib/X';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';
	import DialogOverlay from './dialog-overlay.svelte';

	let {
		ref = $bindable(null),
		busy = false,
		class: className,
		children,
		...rest
	}: DialogPrimitive.ContentProps & { busy?: boolean } = $props();

	const whenDismissed = $derived(busy ? 'ignore' : 'close');
</script>

<DialogPrimitive.Portal>
	<DialogOverlay />
	<DialogPrimitive.Content
		bind:ref
		class={cn(
			'fixed top-1/2 left-1/2 z-50 grid w-[calc(100%-2rem)] max-w-lg -translate-x-1/2 -translate-y-1/2 grid-cols-[minmax(0,1fr)] gap-4 rounded-lg border border-line bg-surface-raised p-6 break-words text-fg shadow-modal data-[state=open]:animate-pop-in',
			className
		)}
		escapeKeydownBehavior={whenDismissed}
		interactOutsideBehavior={whenDismissed}
		{...rest}
	>
		{@render children?.()}
		<DialogPrimitive.Close
			disabled={busy}
			class="absolute top-3 right-3 inline-flex size-8 items-center justify-center rounded-md text-fg-muted hover:bg-selected hover:text-fg disabled:pointer-events-none disabled:opacity-50"
		>
			<Icon icon={X} size="sm" label="Fechar" />
		</DialogPrimitive.Close>
	</DialogPrimitive.Content>
</DialogPrimitive.Portal>
