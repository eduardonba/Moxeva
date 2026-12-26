import { afterEach, describe, expect, it, vi } from 'vitest';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { callApi } from './browser.js';

function answer(status: number, body?: unknown, headers: HeadersInit = {}) {
	const fetch = vi.fn<typeof globalThis.fetch>(() =>
		Promise.resolve(
			new Response(body === undefined ? null : JSON.stringify(body), { status, headers })
		)
	);
	vi.stubGlobal('fetch', fetch);
	return fetch;
}

afterEach(() => void vi.unstubAllGlobals());

describe('callApi', () => {
	it('chama a API pelo próprio site e devolve os dados', async () => {
		const fetch = answer(200, { total: '45.00' });
		const signal = new AbortController().signal;
		const result = await callApi('/t/lume/budgets/preview', {
			method: 'POST',
			body: { items: [] },
			signal
		});
		expect(result).toEqual({ ok: true, data: { total: '45.00' } });
		const [url, init] = fetch.mock.calls[0];
		expect(url).toBe('/api/v1/t/lume/budgets/preview');
		expect(init).toMatchObject({ method: 'POST', body: '{"items":[]}', signal });
		expect(new Headers(init?.headers).get('content-type')).toBe('application/json');
	});

	it('resposta sem conteúdo também é sucesso', async () => {
		answer(204);
		expect(await callApi('/x', { method: 'DELETE' })).toEqual({ ok: true, data: undefined });
	});

	it('sessão encerrada é avisada a quem chamou, sem mudar de página', async () => {
		answer(401, { type: 'unauthenticated', title: '', status: 401 });
		expect(await callApi('/x')).toMatchObject({ ok: false, reason: 'signed-out', status: 401 });
	});

	it('recusa traz o motivo e os campos em português', async () => {
		const problem = {
			type: 'validation',
			title: '',
			status: 422,
			errors: [{ field: 'items.0.name', code: 'required', message: 'Informe o nome.' }]
		};
		answer(422, problem);
		expect(await callApi('/x')).toMatchObject({
			ok: false,
			reason: 'refused',
			status: 422,
			problem,
			fields: { 'items.0.name': 'Informe o nome.' }
		});
	});

	it('429 diz quanto esperar', async () => {
		answer(429, { type: 'rate-limited', title: '', status: 429 }, { 'retry-after': '61' });
		expect(await callApi('/x')).toMatchObject({
			ok: false,
			reason: 'refused',
			message: 'Tentativas demais. Tente de novo em 2 minutos.'
		});
	});

	it.each([
		['erro da API', () => answer(503, { type: 'busy', title: '', status: 503 })],
		['página de erro no lugar de JSON', () => answer(502)],
		['sem internet', () => vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError()))],
		[
			'sucesso com conteúdo ilegível',
			() => vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('<html>')))
		]
	])('%s é falta de serviço, e nunca uma exceção', async (_, arrange) => {
		arrange();
		expect(await callApi('/x')).toMatchObject({
			ok: false,
			reason: 'unavailable',
			message: UNAVAILABLE_MESSAGE
		});
	});
});
