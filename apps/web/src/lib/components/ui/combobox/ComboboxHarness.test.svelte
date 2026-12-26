<!-- Só para testes: o campo com busca, com rótulo e a opção de criar. -->
<script lang="ts">
	import { SearchCombobox, type SearchOption, type SearchResult } from './index.js';

	let {
		search,
		onselect = () => {},
		clearOnSelect = false,
		oncreate
	}: {
		search: (text: string, signal: AbortSignal) => Promise<SearchResult | null>;
		onselect?: (option: SearchOption) => void;
		clearOnSelect?: boolean;
		oncreate?: (text: string) => void;
	} = $props();
</script>

<label for="customer">Cliente</label>
<SearchCombobox
	id="customer"
	{search}
	{onselect}
	{clearOnSelect}
	{oncreate}
	createLabel={(text) => `Cadastrar ${text}`}
	emptyText="Nenhum cliente encontrado"
/>
