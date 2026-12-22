<!--
  Paginação: no máximo 7 itens (getPageItems). Cada página é um botão com nome
  "Página N"; a atual tem aria-current="page". Lista vazia (total 0) não mostra nada;
  página fora do intervalo é tratada como a mais próxima.
-->
<script lang="ts">
	import CaretLeft from 'phosphor-svelte/lib/CaretLeft';
	import CaretRight from 'phosphor-svelte/lib/CaretRight';
	import { buttonVariants } from '#lib/components/ui/button/variants.js';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';
	import { clampPage, getPageItems } from '#lib/utils/pagination.js';

	let {
		page = $bindable(1),
		total,
		label = 'Paginação',
		class: className
	}: { page?: number; total: number; label?: string; class?: string } = $props();

	const current = $derived(clampPage(page, total));
	const items = $derived(total >= 1 ? getPageItems(current, total) : []);
	const go = (target: number) => {
		page = clampPage(target, total);
	};
</script>

{#if total >= 1}
	<nav aria-label={label} class={cn('flex items-center gap-1', className)}>
		<button
			type="button"
			class={buttonVariants({ variant: 'ghost', size: 'sm' })}
			disabled={current <= 1}
			onclick={() => go(current - 1)}
		>
			<Icon icon={CaretLeft} size="sm" />
			Anterior
		</button>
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
						<button
							type="button"
							aria-label={`Página ${item}`}
							aria-current={item === current ? 'page' : undefined}
							class={cn(
								buttonVariants({ variant: 'ghost', size: 'sm' }),
								'w-8 px-0 tabular-nums',
								item === current && 'border border-line-input bg-surface'
							)}
							onclick={() => go(item)}
						>
							{item}
						</button>
					{/if}
				</li>
			{/each}
		</ul>
		<button
			type="button"
			class={buttonVariants({ variant: 'ghost', size: 'sm' })}
			disabled={current >= total}
			onclick={() => go(current + 1)}
		>
			Próxima
			<Icon icon={CaretRight} size="sm" />
		</button>
	</nav>
{/if}
