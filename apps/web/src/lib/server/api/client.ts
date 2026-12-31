import type { RequestEvent } from '@sveltejs/kit';
import createClient from 'openapi-fetch';
import { API_INTERNAL_URL, BFF_API_TIMEOUT_MS } from '$app/env/private';
import type { paths } from '#lib/api/schema.js';
import {
	ADMIN_COOKIE,
	readAdminToken,
	readSessionToken,
	SESSION_COOKIE
} from '#lib/server/auth/cookie.js';
import { problem } from './proxy.js';

/**
 * Cliente tipado da API para uso no servidor (load functions e form actions).
 * Os tipos vêm de `src/lib/api/schema.d.ts`, gerado do OpenAPI da API Rust:
 * rode `pnpm --filter web api:types` depois de mudar a API.
 *
 * Falha de rede e tempo esgotado viram uma resposta 503: quem chama trata um caso só.
 */
export function createApiClient(
	fetchFn: typeof fetch = fetch,
	headers: Record<string, string> = {}
) {
	return createClient<paths>({
		baseUrl: API_INTERNAL_URL,
		headers,
		fetch: async (request) => {
			try {
				return await fetchFn(request, { signal: AbortSignal.timeout(BFF_API_TIMEOUT_MS) });
			} catch (cause) {
				console.error('falha ao chamar a API', {
					requestId: headers['x-request-id'],
					method: request.method,
					reason: cause instanceof Error ? cause.name : 'desconhecido'
				});
				return problem(503, 'service-unavailable', 'API indisponível');
			}
		}
	});
}

export type ApiClient = ReturnType<typeof createApiClient>;

type ClientEvent = Pick<RequestEvent, 'cookies' | 'getClientAddress' | 'request' | 'url'>;

/**
 * Cliente que fala com a API em nome de quem fez a requisição. Da requisição original seguem
 * a sessão, o navegador e a origem, que a API confere de novo; o endereço é definido aqui.
 */
export function apiFor(event: ClientEvent, fetchFn: typeof fetch = fetch): ApiClient {
	return clientFor(event, fetchFn);
}

/**
 * O mesmo, com o cookie da administração do Moxeva. É o único lugar que o envia: use só nas rotas de
 * `/admin`.
 */
export function adminApiFor(event: ClientEvent, fetchFn: typeof fetch = fetch): ApiClient {
	return clientFor(event, fetchFn, readAdminToken(event.cookies));
}

function clientFor(event: ClientEvent, fetchFn: typeof fetch, adminToken?: string): ApiClient {
	const headers: Record<string, string> = {
		// Um GET da mesma origem não traz Origin, e a página pode precisar de um POST na API.
		origin: event.request.headers.get('origin') ?? event.url.origin,
		'x-forwarded-for': event.getClientAddress(),
		'x-request-id': crypto.randomUUID()
	};
	const token = readSessionToken(event.cookies);
	const cookies = [
		token && `${SESSION_COOKIE}=${token}`,
		adminToken && `${ADMIN_COOKIE}=${adminToken}`
	].filter(Boolean);
	if (cookies.length) headers.cookie = cookies.join('; ');
	const userAgent = event.request.headers.get('user-agent');
	if (userAgent) headers['user-agent'] = userAgent;
	return createApiClient(fetchFn, headers);
}
