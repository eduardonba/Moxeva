export { default as SearchCombobox } from './SearchCombobox.svelte';

export interface SearchOption {
	value: string;
	label: string;
	/** Segunda linha, para distinguir nomes iguais. */
	hint?: string;
}

export interface SearchResult<O extends SearchOption = SearchOption> {
	options: O[];
	/** Quantos existem, contando os que não couberam. */
	total: number;
}
