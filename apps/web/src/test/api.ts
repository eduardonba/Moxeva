import { vi } from 'vitest';

export interface ApiRequest {
	method: string;
	/** Caminho e busca, sem a origem. */
	url: string;
	body: unknown;
}

/**
 * Responde às chamadas que a tela faz a `/api`. As outras, como os módulos do Vite, passam direto.
 * Devolve os pedidos na ordem em que chegaram. Desfaça com `vi.restoreAllMocks()`.
 */
export function answerApi(answer: (request: ApiRequest) => unknown): ApiRequest[] {
	const original = window.fetch.bind(window);
	const requests: ApiRequest[] = [];
	vi.spyOn(window, 'fetch').mockImplementation(async (input, init) => {
		const url = new URL(input instanceof Request ? input.url : String(input), location.href);
		if (!url.pathname.startsWith('/api/')) return original(input, init);
		const request = {
			method: init?.method ?? 'GET',
			url: url.pathname + url.search,
			body: init?.body ? (JSON.parse(init.body as string) as unknown) : undefined
		};
		requests.push(request);
		const reply = await answer(request);
		init?.signal?.throwIfAborted();
		return reply instanceof Response ? reply : Response.json(reply);
	});
	return requests;
}

/** Recusa da API, no formato dela. */
export const refusalOf = (
	status: number,
	type: string,
	errors?: { field: string; code: string; message: string }[]
) => Response.json({ type, title: type, status, errors }, { status });
