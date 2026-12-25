/** Vai no envio de quem confirmou na janela. O que não tem volta não acontece sem isto. */
export const CONFIRMED = { confirmado: 'sim' };

/**
 * Endereço de uma form action que mantém o resto do endereço da página, como `?pagina=3`. Sozinho,
 * `?/remover` trocaria tudo depois do "?", e a resposta viria com a primeira página.
 */
export function keepQuery(
	action: `?/${string}`,
	url: { readonly searchParams: Iterable<[string, string]> }
): string {
	// Sem JavaScript, o endereço da página pode trazer o nome da action anterior.
	const kept = [...url.searchParams].filter(([name]) => !name.startsWith('/'));
	return kept.length ? `${action}&${new URLSearchParams(kept).toString()}` : action;
}
