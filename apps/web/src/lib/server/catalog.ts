/**
 * O catálogo /dev/ui fica ligado em `pnpm dev` ou quando UI_CATALOG=enabled.
 * A variável existe para os testes E2E rodarem o catálogo contra o build de
 * produção, com a CSP real. Nunca defini-la em produção.
 */
export function isCatalogEnabled(isDev: boolean, value: string | undefined): boolean {
	return isDev || value === 'enabled';
}
