import type { Cookies } from '@sveltejs/kit';

/** O prefixo `__Host-` faz o navegador exigir `Secure`, `Path=/` e nenhum `Domain`. */
export const SESSION_COOKIE = '__Host-sid';

const ATTRIBUTES = { path: '/', httpOnly: true, secure: true, sameSite: 'lax' } as const;
const SET_SESSION = /^__Host-sid=([0-9a-f]{64});(?:.*;)? *Max-Age=(\d+)/i;
const CLEAR_SESSION = /^__Host-sid=;/;

/** Token do cookie, se tiver o formato que a API gera. */
export function readSessionToken(cookies: Cookies): string | undefined {
	const token = cookies.get(SESSION_COOKIE);
	return token && /^[0-9a-f]{64}$/.test(token) ? token : undefined;
}

export function clearSessionCookie(cookies: Cookies): void {
	cookies.delete(SESSION_COOKIE, ATTRIBUTES);
}

/**
 * Leva o cookie de sessão da resposta da API para o navegador. Só este cookie passa, e os
 * atributos de segurança são sempre os daqui, qualquer que seja a resposta.
 */
export function relaySessionCookie(cookies: Cookies, response: Response): void {
	for (const header of response.headers.getSetCookie()) {
		const [, token, maxAge] = SET_SESSION.exec(header) ?? [];
		if (token && Number(maxAge) > 0) {
			cookies.set(SESSION_COOKIE, token, { ...ATTRIBUTES, maxAge: Number(maxAge) });
		} else if (CLEAR_SESSION.test(header)) {
			clearSessionCookie(cookies);
		}
	}
}
