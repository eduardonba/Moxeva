import type { Cookies } from '@sveltejs/kit';
import { vi } from 'vitest';

export const RECORD_ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';

/**
 * Pedido a uma página da empresa `atelie-lume`, com `respond` no lugar da API. `path` é o que vem
 * depois do endereço da empresa. Quem usa desfaz com `vi.unstubAllGlobals()`.
 */
export function serverEvent(
	path: string,
	respond: (request: Request, index: number) => Response | Promise<Response>,
	{ permissions = [], body, id = RECORD_ID }: Options = {}
) {
	const url = new URL(`https://app.exemplo/t/atelie-lume${path}`);
	const send = vi.fn((request: Request) =>
		Promise.resolve(respond(request.clone(), send.mock.calls.length - 1))
	);
	vi.stubGlobal('fetch', send);
	const event = {
		url,
		params: { slug: 'atelie-lume', id },
		parent: () =>
			Promise.resolve({ tenant: { slug: 'atelie-lume', name: 'Ateliê Lume', permissions } }),
		cookies: { get: () => 'a1'.repeat(32) } as unknown as Cookies,
		getClientAddress: () => '203.0.113.9',
		request: new Request(url, { method: 'POST', body: new URLSearchParams(body) })
	};
	/** Método, caminho e corpo de cada chamada à API, em ordem. */
	const sent = () =>
		Promise.all(
			send.mock.calls.map(async ([request]) => {
				const { pathname, search } = new URL(request.url);
				const text = await request.text();
				return [
					request.method,
					pathname.replace('/v1/t/atelie-lume', '') + search,
					text ? (JSON.parse(text) as unknown) : null
				];
			})
		);
	return { event: event as never, send, sent };
}

interface Options {
	permissions?: string[];
	body?: Record<string, string>;
	/** O `[id]` do endereço. */
	id?: string;
}

export const problem = (status: number, type: string, more = {}) =>
	Response.json({ type, title: '', status, ...more }, { status });

export const noContent = () => new Response(null, { status: 204 });

/** O erro ou o redirecionamento que uma função de rota lança. */
export const thrown = (value: unknown) =>
	Promise.resolve(value).then(
		() => undefined,
		(cause: unknown) => cause
	);
