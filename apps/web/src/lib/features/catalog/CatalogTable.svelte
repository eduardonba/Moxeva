<!-- Itens de uma página do catálogo. No celular, código e unidade vão embaixo do nome. -->
<script lang="ts">
	import * as Table from '#lib/components/ui/table/index.js';
	import { formatCurrency } from '#lib/utils/format.js';
	import { KIND_LABEL, type CatalogItem } from './item.js';

	let {
		items,
		href
	}: {
		items: CatalogItem[];
		/** Endereço já resolvido (resolve() de $app/paths) de um item. */
		href: (id: string) => string;
	} = $props();
</script>

<Table.Root class="table-fixed">
	<Table.Caption class="sr-only">Produtos e serviços</Table.Caption>
	<Table.Header>
		<Table.Row>
			<Table.Head>Nome</Table.Head>
			<Table.Head class="w-24 max-sm:hidden">Tipo</Table.Head>
			<Table.Head class="w-36 max-md:hidden">Código</Table.Head>
			<Table.Head class="w-28 max-sm:hidden">Unidade</Table.Head>
			<Table.Head numeric class="w-44">Preço</Table.Head>
		</Table.Row>
	</Table.Header>
	<Table.Body>
		{#each items as item (item.id)}
			<Table.Row>
				<Table.Cell>
					<!-- eslint-disable svelte/no-navigation-without-resolve -->
					<a
						href={href(item.id)}
						title={item.name}
						class="block truncate font-medium hover:underline"
					>
						{item.name}
					</a>
					<!-- eslint-enable svelte/no-navigation-without-resolve -->
					<p class="truncate text-fg-muted sm:hidden">
						{[item.code, item.unit].filter(Boolean).join(' · ')}
					</p>
				</Table.Cell>
				<Table.Cell class="max-sm:hidden">{KIND_LABEL[item.kind]}</Table.Cell>
				<Table.Cell class="truncate max-md:hidden" title={item.code ?? undefined}>
					{item.code}
				</Table.Cell>
				<Table.Cell class="truncate max-sm:hidden">{item.unit}</Table.Cell>
				<Table.Cell numeric class="whitespace-nowrap">{formatCurrency(item.unit_price)}</Table.Cell>
			</Table.Row>
		{/each}
	</Table.Body>
</Table.Root>
