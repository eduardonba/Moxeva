<!--
  Navegação lateral. `collapsible`: entre 768 e 1023 px mostra só ícones, com o rótulo num
  Tooltip (o nome acessível do link continua sendo o rótulo). No Sheet do celular, sempre aberto.
-->
<script lang="ts">
	import { MediaQuery } from 'svelte/reactivity';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { cn } from '#lib/utils/cn.js';
	import { activeNavHref, type NavSection } from './nav.js';

	let {
		nav,
		currentPath,
		collapsible = false,
		onNavigate
	}: {
		nav: NavSection[];
		currentPath: string;
		collapsible?: boolean;
		onNavigate?: () => void;
	} = $props();

	const iconOnly = new MediaQuery('(min-width: 768px) and (max-width: 1023.98px)', false);
	const collapsed = $derived(collapsible && iconOnly.current);
	const activeHref = $derived(activeNavHref(nav, currentPath));
</script>

<nav aria-label="Navegação principal" class="flex flex-col gap-4">
	{#each nav as section, index (section.label ?? index)}
		<div class="flex flex-col gap-0.5">
			{#if section.label}
				<p
					class={cn(
						'px-3 pb-1 text-xs font-medium text-fg-subtle',
						collapsible && 'md:max-lg:sr-only'
					)}
				>
					{section.label}
				</p>
			{/if}
			{#each section.items as item (item.href)}
				<Tooltip.Root disabled={!collapsed}>
					<Tooltip.Trigger>
						{#snippet child({ props })}
							<!-- eslint-disable svelte/no-navigation-without-resolve -- href vem resolvido do chamador -->
							<a
								{...props}
								href={item.href}
								aria-current={item.href === activeHref ? 'page' : undefined}
								onclick={() => onNavigate?.()}
								class={cn(
									'relative flex h-9 items-center gap-3 rounded-md px-3 text-sm text-fg-muted transition-colors duration-(--duration-fast) hover:bg-selected hover:text-fg',
									collapsible && 'md:max-lg:justify-center md:max-lg:px-0',
									item.href === activeHref &&
										'bg-selected font-medium text-on-selected hover:text-on-selected'
								)}
							>
								{#if item.href === activeHref}
									<span
										class="absolute inset-y-1.5 left-0 w-0.5 rounded-full bg-selected-marker"
										aria-hidden="true"
									></span>
								{/if}
								<Icon
									icon={item.icon}
									size="md"
									weight={item.href === activeHref ? 'fill' : 'regular'}
								/>
								<span class={cn('truncate', collapsible && 'md:max-lg:sr-only')}>{item.label}</span>
							</a>
							<!-- eslint-enable svelte/no-navigation-without-resolve -->
						{/snippet}
					</Tooltip.Trigger>
					<Tooltip.Content side="right">{item.label}</Tooltip.Content>
				</Tooltip.Root>
			{/each}
		</div>
	{/each}
</nav>
