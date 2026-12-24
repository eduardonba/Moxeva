import { isRedirect, type Cookies } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { actions } from './+page.server.js';

const url = new URL('https://app.exemplo/sair');

async function signOut(fields: Record<string, string>) {
	const send = vi.fn(() => Promise.resolve(new Response(null, { status: 204 })));
	vi.stubGlobal('fetch', send);
	const cookies = { get: () => 'a1'.repeat(32), delete: vi.fn() };
	const event = {
		url,
		cookies: cookies as unknown as Cookies,
		getClientAddress: () => '203.0.113.9',
		request: new Request(url, { method: 'POST', body: new URLSearchParams(fields) })
	};
	const result = await Promise.resolve(
		actions.default(event as unknown as Parameters<typeof actions.default>[0])
	).catch((cause: unknown) => cause);
	if (!isRedirect(result)) return expect.unreachable();
	expect(send).toHaveBeenCalledTimes(1);
	expect(cookies.delete).toHaveBeenCalledTimes(1);
	return result.location;
}

afterEach(() => vi.unstubAllGlobals());

describe('/sair', () => {
	it.each([
		['sem destino', {}, '/'],
		['de volta ao convite', { voltar: '/convite?token=x' }, '/convite?token=x'],
		['para outro site', { voltar: '//outro.site' }, '/'],
		['para outro site por extenso', { voltar: 'https://outro.site' }, '/']
	])('%s', async (_, fields, expected) => {
		expect(await signOut(fields)).toBe(expected);
	});
});
