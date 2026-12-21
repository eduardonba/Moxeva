<!--
  Botão do Moxeva (base: padrão do shadcn-svelte, restilizado com os tokens).
  Com href vira <a>. loading desabilita o clique, mostra um spinner e marca aria-busy.
-->
<script lang="ts" module>
	import { tv, type VariantProps } from 'tailwind-variants';
	import type { HTMLAnchorAttributes, HTMLButtonAttributes } from 'svelte/elements';
	import type { WithElementRef } from '#lib/utils/cn.js';

	export const buttonVariants = tv({
		base: 'inline-flex shrink-0 items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-colors duration-(--duration-fast) disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50',
		variants: {
			variant: {
				primary: 'bg-action text-on-action hover:bg-action-hover',
				secondary: 'border border-line-input bg-surface text-fg hover:bg-selected',
				ghost: 'text-fg hover:bg-selected',
				danger: 'bg-danger text-on-danger hover:opacity-90'
			},
			size: {
				sm: 'h-8 px-3',
				md: 'h-9 px-4',
				icon: 'size-9'
			}
		},
		defaultVariants: { variant: 'secondary', size: 'md' }
	});

	export type ButtonVariant = VariantProps<typeof buttonVariants>['variant'];
	export type ButtonSize = VariantProps<typeof buttonVariants>['size'];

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
