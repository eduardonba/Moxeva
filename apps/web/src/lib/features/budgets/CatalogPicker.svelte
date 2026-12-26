<!-- Escolha de um item ativo do catálogo. Esvazia-se em seguida, para adicionar outro. -->
<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import { callApi } from '#lib/api/browser.js';
	import type { components } from '#lib/api/schema.js';
	import { SearchCombobox, type SearchOption } from '#lib/components/ui/combobox/index.js';
	import { formatCurrency } from '#lib/utils/format.js';
	import { searchPath } from './search.js';

	type CatalogItem = components['schemas']['CatalogItem'];
	type Option = SearchOption & { item: CatalogItem };

	let {
		slug,
		onselect,
		ref = $bindable(null),
		...rest
	}: Omit<ComponentProps<typeof SearchCombobox>, 'search' | 'onselect' | 'emptyText'> & {
		slug: string;
		onselect: (item: CatalogItem) => void;
	} = $props();

	async function search(text: string, signal: AbortSignal) {
		const result = await callApi<components['schemas']['Page_CatalogItem']>(
			searchPath(slug, 'catalog', text),
			{ signal }
		);
		if (!result.ok) return null;
		const { items, total } = result.data;
		const options = items.map((item): Option => {
			const price = `${formatCurrency(item.unit_price)} por ${item.unit}`;
			return {
				value: item.id,
				label: item.name,
				hint: item.code ? `${item.code} · ${price}` : price,
				item
			};
		});
		return { options, total };
	}
</script>

<SearchCombobox
	bind:ref
	placeholder="Nome ou código"
	{search}
	onselect={({ item }: Option) => onselect(item)}
	clearOnSelect
	emptyText="Nenhum item encontrado"
	{...rest}
/>
