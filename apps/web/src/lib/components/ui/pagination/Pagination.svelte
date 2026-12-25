<!--
  Paginação: no máximo 7 itens (getPageItems). Cada página é um botão com nome
  "Página N"; a atual tem aria-current="page". Lista vazia (total 0) não mostra nada;
  página fora do intervalo é tratada como a mais próxima. Com `href`, as páginas são links e
  funcionam sem JavaScript. No celular, Anterior e Próxima mostram só a seta.
-->
<script lang="ts">
	import CaretLeft from 'phosphor-svelte/lib/CaretLeft';
	import CaretRight from 'phosphor-svelte/lib/CaretRight';
	import type { Snippet } from 'svelte';
	import { buttonVariants } from '#lib/components/ui/button/variants.js';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';
	import { clampPage, getPageItems } from '#lib/utils/pagination.js';

	let {
		page = $bindable(1),
		total,
		href,
		label = 'Paginação',
		class: className
	}: {
		page?: number;
		total: number;
		/** Endereço já resolvido (resolve() de $app/paths) de cada página. */
		href?: (page: number) => string;
		label?: string;
		class?: string;
	} = $props();

	const current = $derived(clampPage(page, total));
	const items = $derived(total >= 1 ? getPageItems(current, total) : []);
	const control = buttonVariants({ variant: 'ghost', size: 'sm' });

	const outside = (target: number) => target < 1 || target > total;
	const attributesOf = (item: number) => ({
		'aria-label': `Página ${item}`,
		'aria-current': item === current ? ('page' as const) : undefined,
		class: cn(
			control,
			'w-8 px-0 tabular-nums',
			item === current && 'border border-line-input bg-surface'
		)
	});

	const go = (target: number) => {
		page = clampPage(target, total);
	};
</script>

{#snippet previous()}
	<Icon icon={CaretLeft} size="sm" />
	<span class="max-sm:sr-only">Anterior</span>
{/snippet}

{#snippet next()}
	<span class="max-sm:sr-only">Próxima</span>
	<Icon icon={CaretRight} size="sm" />
{/snippet}

{#snippet step(target: number, content: Snippet)}
	{#if !href}
		<button type="button" class={control} disabled={outside(target)} onclick={() => go(target)}>
			{@render content()}
		</button>
	{:else if outside(target)}
		<span role="link" aria-disabled="true" class={cn(control, 'pointer-events-none opacity-50')}>
			{@render content()}
		</span>
	{:else}
		<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
		<a href={href(target)} class={control}>{@render content()}</a>
	{/if}
{/snippet}

{#if total >= 1}
	<nav aria-label={label} class={cn('flex items-center gap-1', className)}>
		{@render step(current - 1, previous)}
		<ul class="flex items-center gap-1">
			{#each items as item, index (item === 'ellipsis' ? `ellipsis-${index}` : item)}
				<li>
					{#if item === 'ellipsis'}
						<span
							class="inline-flex size-8 items-center justify-center text-fg-subtle"
							aria-hidden="true"
						>
							…
						</span>
					{:else}
						{#if href}
							<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
							<a href={href(item)} {...attributesOf(item)}>{item}</a>
						{:else}
							<button type="button" {...attributesOf(item)} onclick={() => go(item)}>{item}</button>
						{/if}
					{/if}
				</li>
			{/each}
		</ul>
		{@render step(current + 1, next)}
	</nav>
{/if}
