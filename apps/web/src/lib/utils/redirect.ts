/**
 * Caminho para onde mandar a pessoa depois de entrar. Só aceita um caminho deste site: um
 * endereço externo em `?voltar=` serviria para levar alguém a uma página falsa (open redirect).
 */
export function safeRedirect(raw: string | null | undefined, fallback = '/conta'): string {
	// Barra invertida e caracteres de controle são reescritos ou ignorados pelos navegadores.
	// eslint-disable-next-line no-control-regex
	if (!raw?.startsWith('/') || /[\\\u0000-\u001f]/.test(raw)) return fallback;

	const base = 'http://interno.invalid';
	const url = URL.parse(raw, base);
	// `/.//outro.site` vira `//outro.site` depois de normalizado.
	if (!url || url.origin !== base || url.pathname.startsWith('//')) return fallback;
	return url.pathname + url.search + url.hash;
}
