/**
 * Proxy do BFF (ADR-0001): o navegador chama `/api/*` no próprio SvelteKit, que repassa
 * para a API Rust interna. A API nunca fica exposta e a origem do navegador é única.
 *
 * Regras de segurança aplicadas aqui:
 * - destino fixo: só o host de API_INTERNAL_URL, nunca um host vindo da requisição (SSRF);
 * - métodos que alteram dados exigem header Origin igual à origem do app (CSRF);
 * - headers em allowlist nos dois sentidos; X-Forwarded-For e X-Request-Id são definidos
 *   pelo BFF, nunca copiados do cliente;
 * - a administração do Moxeva não passa por aqui: nem as rotas, nem o cookie dela;
 * - erros de rede viram problem+json genérico, sem detalhes internos.
 */

import { SESSION_COOKIE } from '#lib/server/auth/cookie.js';

export const MUTATING_METHODS = new Set(['POST', 'PUT', 'PATCH', 'DELETE']);

const FORWARDED_REQUEST_HEADERS = [
	'accept',
	'accept-language',
	'content-type',
	'if-match',
	'if-none-match',
	// A API confere a origem de novo e guarda o navegador na lista de dispositivos.
	'origin',
	'user-agent'
] as const;

const FORWARDED_RESPONSE_HEADERS = [
	'cache-control',
	'content-disposition',
	'content-type',
	'etag',
	'last-modified',
	'retry-after',
	'x-request-id'
] as const;

export interface ProxyInput {
	request: Request;
	/** Caminho capturado pela rota `/api/[...path]`, sem a barra inicial. */
	path: string;
	/** Query string original, incluindo `?`, ou vazia. */
	search: string;
	/** Origem pública do app, para a verificação de CSRF. */
	appOrigin: string;
	clientAddress: string;
}

export interface ProxyOptions {
	/** Origem da API (protocolo, host e porta), já validada em src/env.ts. */
	baseUrl: string;
	timeoutMs: number;
	fetch?: typeof fetch;
	requestId?: () => string;
}

/** Monta a URL de destino. O host é sempre o da API, qualquer que seja o caminho recebido. */
export function buildUpstreamUrl(baseUrl: string, path: string, search: string): URL {
	const url = new URL(baseUrl);
	url.pathname = `/${path}`;
	url.search = search;
	return url;
}

/**
 * Se o caminho chega à administração, escrito de qualquer jeito: `%61dmin`, `x/../admin`, `//`. O que
 * não dá para decodificar também é recusado.
 */
export function reachesAdmin(url: URL): boolean {
	let { pathname } = url;
	for (let previous = ''; pathname !== previous;) {
		previous = pathname;
		try {
			pathname = decodeURIComponent(pathname);
		} catch {
			return true;
		}
		// Uma barra ou um `..` que estava em código só aparece agora.
		pathname = new URL(url.origin + pathname.replace(/[?#].*/s, '')).pathname;
	}
	const [version, area] = pathname.toLowerCase().split('/').filter(Boolean);
	return version === 'v1' && area?.split(';')[0] === 'admin';
}

/** Da sessão comum, só o cookie dela: o navegador manda também o da administração. */
function sessionCookieOf(source: Headers): string | undefined {
	const cookies = source.get('cookie')?.split(/; */) ?? [];
	return cookies.filter((cookie) => cookie.startsWith(`${SESSION_COOKIE}=`)).join('; ');
}

export function problem(status: number, type: string, title: string): Response {
	return new Response(JSON.stringify({ type, title, status }), {
		status,
		headers: { 'content-type': 'application/problem+json', 'cache-control': 'no-store' }
	});
}

function isSameOrigin(request: Request, appOrigin: string): boolean {
	return request.headers.get('origin') === appOrigin;
}

function forwardRequestHeaders(source: Headers, clientAddress: string, requestId: string): Headers {
	const headers = new Headers();
	for (const name of FORWARDED_REQUEST_HEADERS) {
		const value = source.get(name);
		if (value !== null) headers.set(name, value);
	}
	const cookie = sessionCookieOf(source);
	if (cookie) headers.set('cookie', cookie);
	headers.set('x-forwarded-for', clientAddress);
	headers.set('x-request-id', requestId);
	return headers;
}

function forwardResponseHeaders(source: Headers): Headers {
	const headers = new Headers();
	for (const name of FORWARDED_RESPONSE_HEADERS) {
		const value = source.get(name);
		if (value !== null) headers.set(name, value);
	}
	for (const cookie of source.getSetCookie()) {
		headers.append('set-cookie', cookie);
	}
	return headers;
}

export async function proxyRequest(input: ProxyInput, options: ProxyOptions): Promise<Response> {
	const { request } = input;
	const method = request.method.toUpperCase();

	if (MUTATING_METHODS.has(method) && !isSameOrigin(request, input.appOrigin)) {
		return problem(403, 'csrf-origin-mismatch', 'Origem da requisição não permitida');
	}

	const target = buildUpstreamUrl(options.baseUrl, input.path, input.search);
	const requestId = (options.requestId ?? (() => crypto.randomUUID()))();
	if (reachesAdmin(target)) {
		const missing = problem(404, 'not-found', 'Recurso não encontrado');
		// Como o da API: sem o id, daria para saber que este não passou por ela.
		missing.headers.set('x-request-id', requestId);
		return missing;
	}

	const doFetch = options.fetch ?? fetch;
	const hasBody = method !== 'GET' && method !== 'HEAD';

	let upstream: Response;
	try {
		upstream = await doFetch(target, {
			method,
			headers: forwardRequestHeaders(request.headers, input.clientAddress, requestId),
			body: hasBody ? await request.arrayBuffer() : undefined,
			redirect: 'manual',
			signal: AbortSignal.timeout(options.timeoutMs)
		});
	} catch (cause) {
		const timedOut = cause instanceof DOMException && cause.name === 'TimeoutError';
		console.error('falha ao chamar a API', {
			requestId,
			method,
			reason: timedOut ? 'timeout' : 'network'
		});
		return timedOut
			? problem(504, 'upstream-timeout', 'A API demorou demais para responder')
			: problem(502, 'upstream-unavailable', 'API indisponível');
	}

	return new Response(upstream.body, {
		status: upstream.status,
		headers: forwardResponseHeaders(upstream.headers)
	});
}
