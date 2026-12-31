import type { Cookies } from '@sveltejs/kit';
import { describe, expect, it, vi } from 'vitest';
import { homeAfterSignIn, loadSession } from './session.js';

const ME = {
	id: '0190a5b0-0000-7000-8000-000000000000',
	name: 'Ana',
	email: 'ana@x.com',
	tenants: [{ slug: 'atelie-lume', name: 'Ateliê Lume', role: 'owner', suspended: false }],
	last_tenant: null
};

function setup(token: string | undefined, respond: () => Promise<Response>) {
	const cookies = { get: () => token, delete: vi.fn() };
	const fetchFn = vi.fn(respond);
	const event = {
		cookies: cookies as unknown as Cookies,
		getClientAddress: () => '203.0.113.9',
		request: new Request('https://app.exemplo/conta'),
		url: new URL('https://app.exemplo/conta')
	};
	return { cookies, event, fetchFn, result: loadSession(event, fetchFn) };
}

const TOKEN = 'a1'.repeat(32);

describe('loadSession', () => {
	it('sem cookie não chama a API', async () => {
		const { fetchFn, result } = setup(undefined, () => Promise.resolve(Response.json(ME)));
		expect(await result).toEqual({ kind: 'anonymous' });
		expect(fetchFn).not.toHaveBeenCalled();
	});

	it('com sessão válida devolve a pessoa', async () => {
		const { result } = setup(TOKEN, () => Promise.resolve(Response.json(ME)));
		expect(await result).toEqual({ kind: 'active', me: ME });
	});

	// A resposta pode chegar depois de um login ou troca de senha feitos ao mesmo tempo, e apagaria
	// o cookie novo. O antigo não abre nada e é substituído no próximo login.
	it('com sessão encerrada trata como anônimo sem mexer no cookie', async () => {
		const { cookies, result } = setup(TOKEN, () =>
			Promise.resolve(Response.json({}, { status: 401 }))
		);
		expect(await result).toEqual({ kind: 'anonymous' });
		expect(cookies.delete).not.toHaveBeenCalled();
	});

	it('com a API fora do ar ou limitando, não desconecta a pessoa', async () => {
		const failures = [
			() => Promise.resolve(Response.json({}, { status: 503 })),
			() => Promise.resolve(Response.json({}, { status: 429 })),
			() => Promise.reject(new TypeError('fetch failed'))
		];
		for (const respond of failures) {
			const { cookies, result } = setup(TOKEN, respond);
			expect(await result).toEqual({ kind: 'unavailable' });
			expect(cookies.delete).not.toHaveBeenCalled();
		}
	});
});

describe('homeAfterSignIn', () => {
	const destination = (respond: () => Promise<Response>) => {
		const { event, fetchFn } = setup(TOKEN, respond);
		return homeAfterSignIn(event, fetchFn);
	};

	it('leva para a empresa da pessoa', async () => {
		expect(await destination(() => Promise.resolve(Response.json(ME)))).toBe('/t/atelie-lume');
	});

	it('leva para a lista se a API falhar logo depois de entrar', async () => {
		const failed = () => Promise.resolve(Response.json({}, { status: 503 }));
		expect(await destination(failed)).toBe('/empresas');
	});
});
