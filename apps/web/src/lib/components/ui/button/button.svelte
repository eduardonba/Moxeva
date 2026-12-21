<!--
  Botão do Moxeva (base: padrão do shadcn-svelte, restilizado com os tokens).
  Com href vira <a>. loading desabilita o clique, mostra um spinner e marca aria-busy.
-->
<script lang="ts" module>
	import type { HTMLAnchorAttributes, HTMLButtonAttributes } from 'svelte/elements';
	import type { WithElementRef } from '#lib/utils/cn.js';
	import type { ButtonSize, ButtonVariant } from './variants.js';

	export type ButtonProps = WithElementRef<HTMLButtonAttributes> &
		WithElementRef<HTMLAnchorAttributes> & {
			variant?: ButtonVariant;
			size?: ButtonSize;
			loading?: boolean;
		};
</script>

<script lang="ts">
	import CircleNotch from 'phosphor-svelte/lib/CircleNotch';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';
	import { buttonVariants } from './variants.js';

	let {
		class: className,
		variant,
		size,
		loading = false,
		ref = $bindable(null),
		href = undefined,
		type = 'button',
		disabled,
		children,
		...rest
	}: ButtonProps = $props();

	const inactive = $derived(Boolean(disabled) || loading);
</script>

{#if href}
	<!-- Quem usa o Button passa o href já resolvido (resolve() de $app/paths). -->
	<!-- eslint-disable svelte/no-navigation-without-resolve -->
	<a
		bind:this={ref}
		class={cn(buttonVariants({ variant, size }), className)}
		href={inactive ? undefined : href}
		aria-disabled={inactive || undefined}
		aria-busy={loading || undefined}
		role={inactive ? 'link' : undefined}
		tabindex={inactive ? -1 : undefined}
		{...rest}
	>
		{#if loading}<Icon icon={CircleNotch} size="sm" class="motion-safe:animate-spin" />{/if}
		{@render children?.()}
	</a>
	<!-- eslint-enable svelte/no-navigation-without-resolve -->
{:else}
	<button
		bind:this={ref}
		class={cn(buttonVariants({ variant, size }), className)}
		{type}
		disabled={inactive}
		aria-busy={loading || undefined}
		{...rest}
	>
		{#if loading}<Icon icon={CircleNotch} size="sm" class="motion-safe:animate-spin" />{/if}
		{@render children?.()}
	</button>
{/if}
