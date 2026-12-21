/**
 * Tema claro, escuro ou do sistema, guardado num cookie lido pelo servidor.
 * O hook escreve data-theme no <html> antes de enviar a página: sem script inline
 * e sem piscar na carga. "system" deixa o CSS seguir prefers-color-scheme.
 */

export const THEMES = ['light', 'dark', 'system'] as const;
export type Theme = (typeof THEMES)[number];

export const THEME_COOKIE = 'moxeva-theme';

const ONE_YEAR_SECONDS = 31_536_000;

/** Aceita só os valores da lista; qualquer outra coisa vira "system". */
export function parseTheme(value: string | null | undefined): Theme {
	return THEMES.find((theme) => theme === value) ?? 'system';
}

/** Cookie do tema. Não é sensível (só preferência visual), por isso não é HttpOnly. */
export function themeCookie(theme: Theme, secure: boolean): string {
	const cookie = `${THEME_COOKIE}=${theme}; Path=/; Max-Age=${ONE_YEAR_SECONDS}; SameSite=Lax`;
	return secure ? `${cookie}; Secure` : cookie;
}

/** Troca o marcador do app.html pelo tema do cookie (sempre um valor da lista). */
export function applyThemePlaceholder(html: string, cookieValue: string | undefined): string {
	return html.replace('%moxeva.theme%', parseTheme(cookieValue));
}
