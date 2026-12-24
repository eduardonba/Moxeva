import { isActionFailure, type Cookies } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { actions } from './+page.server.js';

const url = new URL('https://app.exemplo/empresas');

function leave(slug: string, response = new Response(null, { status: 204 })) {
	const send = vi.fn<typeof fetch>(() => Promise.resolve(response));
	vi.stubGlobal('fetch', send);
	const event = {
		url,
		cookies: { get: () => 'a1'.repeat(32) } as unknown as Cookies,
		getClientAddress: () => '203.0.113.9',
		request: new Request(url, { method: 'POST', body: new URLSearchParams({ slug }) })
	};
	return { send, result: actions.sair(event as never) };
}

afterEach(() => vi.unstubAllGlobals());

describe('sair de uma empresa', () => {
	it('sai da empresa da linha', async () => {
		const { send, result } = leave('atelie-lume');
		expect(await result).toEqual({
			place: 'empresas',
			notice: { kind: 'success', text: 'Você saiu da empresa' }
		});
		const request = send.mock.calls[0][0] as Request;
		expect([request.method, new URL(request.url).pathname]).toEqual([
			'POST',
			'/v1/t/atelie-lume/leave'
		]);
	});

	it('o único Dono fica sabendo o que fazer antes', async () => {
		const problem = { type: 'last-owner', title: '', status: 409 };
		const result = await leave('atelie-lume', Response.json(problem, { status: 409 })).result;
		expect(isActionFailure(result)).toBe(true);
		const text = 'Você é o único Dono. Torne outra pessoa Dono antes de sair.';
		expect(result).toMatchObject({ status: 409, data: { notice: { kind: 'error', text } } });
	});

	it.each(['', '..', 'Lume', 'lume/members'])('endereço "%s" nem chega à API', async (slug) => {
		const { send, result } = leave(slug);
		expect(isActionFailure(await result)).toBe(true);
		expect(send).not.toHaveBeenCalled();
	});
});
