<!--
  Cabeçalho de coluna: sempre scope="col". numeric alinha à direita.
  Com `sort`, o título vira botão, mostra a direção e a anuncia (aria-sort). Quem ordena é a página.
-->
<script lang="ts">
	import type { HTMLThAttributes } from 'svelte/elements';
	import CaretDown from 'phosphor-svelte/lib/CaretDown';
	import CaretUp from 'phosphor-svelte/lib/CaretUp';
	import CaretUpDown from 'phosphor-svelte/lib/CaretUpDown';
	import { Icon } from '#lib/components/ui/icon/index.js';
	import { cn } from '#lib/utils/cn.js';
	import type { SortDirection } from './types.js';

	let {
		numeric = false,
		sort,
		onsort,
		class: className,
		children,
		...rest
	}: HTMLThAttributes & {
		numeric?: boolean;
		sort?: SortDirection;
		onsort?: () => void;
	} = $props();

	const SORT = {
		asc: { aria: 'ascending', icon: CaretUp },
		desc: { aria: 'descending', icon: CaretDown },
		none: { aria: 'none', icon: CaretUpDown }
	} as const;
</script>

<th
	scope="col"
	aria-sort={sort && SORT[sort].aria}
	class={cn(
		'h-9 px-3 text-left align-middle text-xs font-medium whitespace-nowrap text-fg-muted',
		numeric && 'text-right',
		className
	)}
	{...rest}
>
	{#if sort}
		<button
			type="button"
			class={cn('inline-flex h-9 items-center gap-1 hover:text-fg', sort !== 'none' && 'text-fg')}
			onclick={() => onsort?.()}
		>
			{@render children?.()}
			<Icon icon={SORT[sort].icon} size="sm" />
		</button>
	{:else}
		{@render children?.()}
	{/if}
</th>
