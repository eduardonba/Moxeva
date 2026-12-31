import type { Cookies } from '@sveltejs/kit';

/** O prefixo `__Host-` faz o navegador exigir `Secure`, `Path=/` e nenhum `Domain`. */
export const SESSION_COOKIE = '__Host-sid';

/** Só a área da administração do Moxeva usa. Vale junto com a sessão comum, e nunca no lugar dela. */
export const ADMIN_COOKIE = '__Host-admin';

const ATTRIBUTES = { path: '/', httpOnly: true, secure: true, sameSite: 'lax' } as const;
/** `Strict`: nem um link de outro site abre a administração. */
const ADMIN_ATTRIBUTES = { ...ATTRIBUTES, sameSite: 'strict' } as const;
const SET_COOKIE = /^(__Host-[a-z]+)=([0-9a-f]{64});(?:.*;)? *Max-Age=(\d+)/i;

/** Token do cookie, se tiver o formato que a API gera. */
export const readSessionToken = (cookies: Cookies) => readToken(cookies, SESSION_COOKIE);
export const readAdminToken = (cookies: Cookies) => readToken(cookies, ADMIN_COOKIE);

function readToken(cookies: Cookies, name: string): string | undefined {
	const token = cookies.get(name);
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
	relay(cookies, response, SESSION_COOKIE, ATTRIBUTES);
}

/** O mesmo, com o cookie da administração. */
export function relayAdminCookie(cookies: Cookies, response: Response): void {
	relay(cookies, response, ADMIN_COOKIE, ADMIN_ATTRIBUTES);
}

function relay(
	cookies: Cookies,
	response: Response,
	name: string,
	attributes: typeof ATTRIBUTES | typeof ADMIN_ATTRIBUTES
): void {
	for (const header of response.headers.getSetCookie()) {
		const [, found, token, maxAge] = SET_COOKIE.exec(header) ?? [];
		if (found === name && token && Number(maxAge) > 0) {
			cookies.set(name, token, { ...attributes, maxAge: Number(maxAge) });
		} else if (header.startsWith(`${name}=;`)) {
			cookies.delete(name, attributes);
		}
	}
}
