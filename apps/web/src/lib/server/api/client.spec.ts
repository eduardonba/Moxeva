import type { Cookies } from '@sveltejs/kit';
import { describe, expect, it, vi } from 'vitest';
import { adminApiFor, apiFor } from './client.js';

const TOKEN = 'a1'.repeat(32);

async function headersSent(
	cookie: string | undefined,
	headers: HeadersInit,
	clientFor: typeof apiFor = apiFor
) {
	const fetchFn = vi.fn((input: RequestInfo | URL) => {
		void input;
		return Promise.resolve(Response.json({ status: 'ok' }));
	});
	const event = {
		cookies: { get: () => cookie } as unknown as Cookies,
		getClientAddress: () => '203.0.113.9',
		request: new Request('https://app.exemplo/conta', { headers }),
		url: new URL('https://app.exemplo/conta')
	};
	await clientFor(event, fetchFn).GET('/health/live');
	return Object.fromEntries((fetchFn.mock.calls[0][0] as Request).headers);
}

describe('apiFor', () => {
	it('envia a sessão, o navegador, o endereço e a origem, e nada mais do cliente', async () => {
		const headers = await headersSent(TOKEN, {
			'user-agent': 'Firefox',
			'x-forwarded-for': '1.1.1.1',
			authorization: 'Bearer x'
		});
		expect(headers).toEqual({
			cookie: `__Host-sid=${TOKEN}`,
			origin: 'https://app.exemplo',
			'user-agent': 'Firefox',
			'x-forwarded-for': '203.0.113.9',
			'x-request-id': expect.stringMatching(/^[0-9a-f-]{36}$/) as string
		});
	});

	it('repassa a origem que o navegador enviou, para a API conferir de novo', async () => {
		const headers = await headersSent(TOKEN, { origin: 'https://outro.exemplo' });
		expect(headers.origin).toBe('https://outro.exemplo');
	});

	it('não envia cookie sem sessão nem com valor fora do formato', async () => {
		for (const cookie of [undefined, 'curto; admin=1']) {
			expect(await headersSent(cookie, {})).not.toHaveProperty('cookie');
		}
	});
});

describe('adminApiFor', () => {
	it('é o único que envia o cookie da administração, junto com a sessão', async () => {
		expect((await headersSent(TOKEN, {}, adminApiFor)).cookie).toBe(
			`__Host-sid=${TOKEN}; __Host-admin=${TOKEN}`
		);
		expect((await headersSent(TOKEN, {})).cookie).toBe(`__Host-sid=${TOKEN}`);
		expect(await headersSent('curto', {}, adminApiFor)).not.toHaveProperty('cookie');
	});
});
