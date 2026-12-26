<!-- Escolha de um cliente ativo da empresa, por nome, documento, e-mail ou telefone. -->
<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import { callApi } from '#lib/api/browser.js';
	import type { components } from '#lib/api/schema.js';
	import { SearchCombobox, type SearchOption } from '#lib/components/ui/combobox/index.js';
	import { formatDocument } from '#lib/utils/document.js';
	import { searchPath } from './search.js';

	type Schemas = components['schemas'];

	let {
		slug,
		onselect,
		ref = $bindable(null),
		...rest
	}: Omit<ComponentProps<typeof SearchCombobox>, 'search' | 'onselect' | 'emptyText'> & {
		slug: string;
		onselect: (customer: { id: string; name: string }) => void;
	} = $props();

	async function search(text: string, signal: AbortSignal) {
		const result = await callApi<Schemas['Page_CustomerSummary']>(
			searchPath(slug, 'customers', text),
			{ signal }
		);
		if (!result.ok) return null;
		const { items, total } = result.data;
		const options = items.map(({ id, name, document, email, phone }): SearchOption => ({
			value: id,
			label: name,
			hint: (document && formatDocument(document)) ?? email ?? phone ?? undefined
		}));
		return { options, total };
	}
</script>

<SearchCombobox
	bind:ref
	placeholder="Nome, documento, e-mail ou telefone"
	{search}
	onselect={({ value, label }: SearchOption) => onselect({ id: value, name: label })}
	emptyText="Nenhum cliente ativo encontrado"
	{...rest}
/>
