const SLUG = /^[a-z0-9]+(-[a-z0-9]+)*$/;

/**
 * Endereço de empresa, no formato que a API gera. O texto vira parte do caminho da chamada à API:
 * qualquer outra coisa é recusada sem chegar a ela.
 */
export const isSlug = (value: string): boolean =>
	value.length >= 3 && value.length <= 50 && SLUG.test(value);
