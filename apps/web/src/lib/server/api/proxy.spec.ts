import { describe, expect, it, vi } from 'vitest';
import {
	buildUpstreamUrl,
	proxyRequest,
	reachesAdmin,
	type ProxyInput,
	type ProxyOptions
} from './proxy';

const APP_ORIGIN = 'http://localhost:5173';
const API = 'http://127.0.0.1:8080';

function input(request: Request, path = 'v1/recurso', search = ''): ProxyInput {
	return { request, path, search, appOrigin: APP_ORIGIN, clientAddress: '203.0.113.7' };
}

function options(fetchMock: typeof fetch, overrides: Partial<ProxyOptions> = {}): ProxyOptions {
	return {
		baseUrl: API,
		timeoutMs: 1_000,
		fetch: fetchMock,
		requestId: () => 'req-1',
		...overrides
	};
}

function upstreamOk(body = '{"ok":true}', headers: HeadersInit = {}) {
	return vi.fn<typeof fetch>(() =>
		Promise.resolve(
			new Response(body, {
				status: 200,
				headers: { 'content-type': 'application/json', ...headers }
			})
		)
	);
}

function sentRequest(fetchMock: ReturnType<typeof upstreamOk>) {
	const [url, init] = fetchMock.mock.calls[0];
	return { url: url as URL, init: init as RequestInit, headers: new Headers(init?.headers) };
}

describe('buildUpstreamUrl', () => {
	it('mantém sempre o host da API, mesmo com caminhos maliciosos', () => {
		for (const path of [
			'../../etc/passwd',
			'//evil.example/x',
			'http://evil.example/',
			'%2e%2e/admin'
		]) {
			const url = buildUpstreamUrl(API, path, '');
			expect(url.origin).toBe(API);
		}
	});

	it('preserva a query string', () => {
		expect(buildUpstreamUrl(API, 'v1/clientes', '?page=2').href).toBe(`${API}/v1/clientes?page=2`);
	});
});

describe('proxyRequest', () => {
	it('repassa GET para a API e devolve status e corpo', async () => {
		const fetchMock = upstreamOk();
		const response = await proxyRequest(
			input(new Request(`${APP_ORIGIN}/api/v1/recurso`)),
			options(fetchMock)
		);

		expect(response.status).toBe(200);
		expect(await response.json()).toEqual({ ok: true });
		expect(sentRequest(fetchMock).url.href).toBe(`${API}/v1/recurso`);
	});

	it('recusa métodos que alteram dados sem Origin igual à do app (CSRF)', async () => {
		const fetchMock = upstreamOk();
		for (const origin of [null, 'https://evil.example']) {
			const headers = new Headers({ 'content-type': 'application/json' });
			if (origin) headers.set('origin', origin);
			const request = new Request(`${APP_ORIGIN}/api/v1/recurso`, {
				method: 'POST',
				headers,
				body: '{}'
			});

			const response = await proxyRequest(input(request), options(fetchMock));

			expect(response.status).toBe(403);
			expect(response.headers.get('content-type')).toBe('application/problem+json');
		}
		expect(fetchMock).not.toHaveBeenCalled();
	});

	it('aceita POST da mesma origem e repassa o corpo', async () => {
		const fetchMock = upstreamOk();
		const request = new Request(`${APP_ORIGIN}/api/v1/recurso`, {
			method: 'POST',
			headers: { origin: APP_ORIGIN, 'content-type': 'application/json' },
			body: '{"nome":"Ana"}'
		});

		const response = await proxyRequest(input(request), options(fetchMock));

		expect(response.status).toBe(200);
		const sent = sentRequest(fetchMock);
		expect(sent.init.method).toBe('POST');
		expect(sent.headers.get('origin')).toBe(APP_ORIGIN);
		expect(new TextDecoder().decode(sent.init.body as ArrayBuffer)).toBe('{"nome":"Ana"}');
	});

	it('repassa só headers permitidos e define X-Forwarded-For e X-Request-Id pelo servidor', async () => {
		const fetchMock = upstreamOk();
		const request = new Request(`${APP_ORIGIN}/api/v1/recurso`, {
			headers: {
				'user-agent': 'Firefox',
				accept: 'application/json',
				cookie: '__Host-sid=abc',
				authorization: 'Bearer roubado',
				host: 'evil.example',
				'x-forwarded-for': '10.0.0.1',
				'x-request-id': 'forjado'
			}
		});

		await proxyRequest(input(request), options(fetchMock));

		const { headers } = sentRequest(fetchMock);
		expect(headers.get('accept')).toBe('application/json');
		expect(headers.get('cookie')).toBe('__Host-sid=abc');
		expect(headers.get('authorization')).toBeNull();
		expect(headers.get('user-agent')).toBe('Firefox');
		expect(headers.get('x-forwarded-for')).toBe('203.0.113.7');
		expect(headers.get('x-request-id')).toBe('req-1');
	});

	it('devolve só headers de resposta permitidos, incluindo vários Set-Cookie', async () => {
		const upstreamHeaders = new Headers({
			'content-type': 'application/json',
			'x-request-id': 'req-1',
			server: 'interno',
			location: 'http://api:8080/interno'
		});
		upstreamHeaders.append('set-cookie', 'a=1; Path=/; HttpOnly');
		upstreamHeaders.append('set-cookie', 'b=2; Path=/; HttpOnly');
		const fetchMock = vi.fn<typeof fetch>(() =>
			Promise.resolve(new Response('{}', { status: 201, headers: upstreamHeaders }))
		);

		const response = await proxyRequest(
			input(new Request(`${APP_ORIGIN}/api/v1/recurso`)),
			options(fetchMock)
		);

		expect(response.status).toBe(201);
		expect(response.headers.get('x-request-id')).toBe('req-1');
		expect(response.headers.get('server')).toBeNull();
		expect(response.headers.get('location')).toBeNull();
		expect(response.headers.getSetCookie()).toEqual([
			'a=1; Path=/; HttpOnly',
			'b=2; Path=/; HttpOnly'
		]);
	});

	it('responde 502 genérico quando a API está fora do ar', async () => {
		const fetchMock = vi.fn<typeof fetch>(() =>
			Promise.reject(new TypeError('fetch failed: connect ECONNREFUSED 127.0.0.1:8080'))
		);
		const consoleError = vi.spyOn(console, 'error').mockImplementation(() => {});

		const response = await proxyRequest(
			input(new Request(`${APP_ORIGIN}/api/v1/recurso`)),
			options(fetchMock)
		);

		expect(response.status).toBe(502);
		const body = await response.text();
		expect(body).not.toContain('ECONNREFUSED');
		expect(body).not.toContain('127.0.0.1');
		consoleError.mockRestore();
	});

	it('responde 504 quando a API passa do tempo limite', async () => {
		const fetchMock = vi.fn<typeof fetch>(
			(_url, init) =>
				new Promise((_resolve, reject) => {
					// Reproduz o fetch real: ao abortar por tempo, rejeita com o DOMException do sinal.
					init?.signal?.addEventListener('abort', () =>
						reject(init.signal?.reason instanceof Error ? init.signal.reason : new Error('abort'))
					);
				})
		);
		const consoleError = vi.spyOn(console, 'error').mockImplementation(() => {});

		const response = await proxyRequest(
			input(new Request(`${APP_ORIGIN}/api/v1/recurso`)),
			options(fetchMock, { timeoutMs: 100 })
		);

		expect(response.status).toBe(504);
		consoleError.mockRestore();
	});

	it('a administração não existe por aqui, escrita de qualquer jeito', async () => {
		const fetchMock = upstreamOk();
		for (const path of [
			'v1/admin',
			'v1/admin/',
			'v1/admin/session',
			'v1/x/../admin/tenants',
			'v1/%2e%2e/v1/admin',
			'v1/x%2f..%2fadmin',
			'v1/x%5c..%5cadmin',
			'v1//admin',
			'//v1/admin',
			'v1/./admin',
			'v1/%61dmin',
			'v1/%2561dmin',
			'v1/%252561dmin/session',
			'V1/ADMIN',
			'v1/admin;x=1/session',
			'v1/admin?x',
			'v1/%zz'
		]) {
			for (const method of ['GET', 'PUT']) {
				const request = new Request(`${APP_ORIGIN}/api/v1/x`, {
					method,
					headers: { origin: APP_ORIGIN }
				});
				const response = await proxyRequest(input(request, path), options(fetchMock));
				expect(response.status, path).toBe(404);
				// O 404 da API tem o id. A falta dele diria que este não passou por ela.
				expect(response.headers.get('x-request-id')).toBe('req-1');
				expect(await response.json()).toEqual({
					type: 'not-found',
					title: 'Recurso não encontrado',
					status: 404
				});
			}
		}
		expect(fetchMock).not.toHaveBeenCalled();
	});

	it.each(['v1/t/admin/customers', 'v1/administracao', 'v1/t/a%20b', 'admin/v1', ''])(
		'%s não é a administração',
		(path) => {
			expect(reachesAdmin(buildUpstreamUrl(API, path, '?x=/v1/admin'))).toBe(false);
		}
	);

	it('o cookie da administração não segue, nem outro que não seja o da sessão', async () => {
		const fetchMock = upstreamOk();
		const send = (cookie: string) =>
			proxyRequest(
				input(new Request(`${APP_ORIGIN}/api/v1/recurso`, { headers: { cookie } })),
				options(fetchMock)
			);
		await send('moxeva-theme=dark; __Host-admin=segredo; __Host-sid=abc;x__Host-sid=y');
		expect(sentRequest(fetchMock).headers.get('cookie')).toBe('__Host-sid=abc');
		fetchMock.mockClear();
		await send('__Host-admin=segredo');
		expect(sentRequest(fetchMock).headers.has('cookie')).toBe(false);
	});
});
