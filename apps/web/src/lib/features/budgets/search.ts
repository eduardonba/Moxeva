/** Caminho de uma busca na API da empresa. Só os cadastros ativos. */
export function searchPath(slug: string, records: 'customers' | 'catalog', text: string): string {
	const query = text ? `?${new URLSearchParams({ q: text })}` : '';
	return `/t/${slug}/${records}${query}`;
}
