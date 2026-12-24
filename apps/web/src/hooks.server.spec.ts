import { isRedirect, type RequestEvent } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { handle } from './hooks.server.js';

const TOKEN = 'a1'.repeat(32);
const ME = {
	id: '0190a5b0-0000-7000-8000-000000000000',
	name: 'Ana',
	email: 'ana@x.com',
	tenants: [{ slug: 'atelie-lume', name: 'Ateliê Lume', role: 'owner' }],
	last_tenant: null
};

afterEach(() => vi.unstubAllGlobals());

async function run(routeId: string | null, options: { path?: string; signedIn?: boolean } = {}) {
	const locals = {} as App.Locals;
	const url = new URL(`https://app.exemplo${options.path ?? '/conta'}`);
	const event = {
		cookies: {
			get: (name: string) => (name === '__Host-sid' && options.signedIn ? TOKEN : undefined),
			delete: vi.fn()
		},
		getClientAddress: () => '203.0.113.9',
		locals,
		request: new Request(url),
		route: { id: routeId },
		url
	} as unknown as RequestEvent;
	const resolve = vi.fn(() => Promise.resolve(new Response('<html></html>')));
	const result = await Promise.resolve(handle({ event, resolve })).then(
		(response) => ({ response, redirectedTo: undefined }),
		(cause: unknown) => {
			if (!isRedirect(cause)) throw cause;
			return { response: undefined, redirectedTo: `${cause.status} ${cause.location}` };
		}
	);
	return { ...result, locals, resolve };
}

function stubApi(respond: () => Promise<Response>) {
	const fetchFn = vi.fn(respond);
	vi.stubGlobal('fetch', fetchFn);
	return fetchFn;
}

describe('sessão', () => {
	it('sem cookie, a área privada manda entrar sem consultar a API', async () => {
		const fetchFn = stubApi(() => Promise.resolve(Response.json(ME)));
		const { redirectedTo, resolve } = await run('/(app)/conta', { path: '/conta?a=1' });
		expect(redirectedTo).toBe('303 /entrar?voltar=%2Fconta%3Fa%3D1');
		expect(resolve).not.toHaveBeenCalled();
		expect(fetchFn).not.toHaveBeenCalled();
	});

	it('com sessão válida, guarda a pessoa e segue', async () => {
		stubApi(() => Promise.resolve(Response.json(ME)));
		const { locals, response } = await run('/(app)/conta', { signedIn: true });
		expect(locals.session).toEqual({ kind: 'active', me: ME });
		expect(response?.status).toBe(200);
	});

	it('com a API fora do ar, não manda entrar de novo', async () => {
		stubApi(() => Promise.reject(new TypeError('fetch failed')));
		const { locals, redirectedTo } = await run('/(app)/conta', { signedIn: true });
		expect(redirectedTo).toBeUndefined();
		expect(locals.session).toEqual({ kind: 'unavailable' });
	});

	it('páginas que não mudam com a sessão não consultam a API', async () => {
		const fetchFn = stubApi(() => Promise.resolve(Response.json(ME)));
		for (const routeId of ['/healthz', '/api/[...path]', '/dev/ui', null]) {
			const { locals } = await run(routeId, { signedIn: true });
			expect(locals.session).toEqual({ kind: 'anonymous' });
		}
		expect(fetchFn).not.toHaveBeenCalled();
	});
});

describe('headers', () => {
	it('áreas de conta não ficam em cache', async () => {
		stubApi(() => Promise.resolve(Response.json(ME)));
		for (const routeId of ['/(app)/conta', '/(auth)/entrar']) {
			const { response } = await run(routeId, { signedIn: true });
			expect(response?.headers.get('cache-control')).toBe('private, no-store');
		}
		const { response } = await run('/dev/ui');
		expect(response?.headers.has('cache-control')).toBe(false);
	});

	// Entrar também conta: `?voltar=` pode trazer o endereço de um convite, com o token dele.
	it('páginas que podem ter um token no endereço só revelam o domínio', async () => {
		for (const [routeId, policy] of [
			['/(auth)/cadastro/confirmar', 'strict-origin'],
			['/(auth)/recuperar-senha/nova', 'strict-origin'],
			['/(auth)/convite', 'strict-origin'],
			['/(auth)/entrar', 'strict-origin'],
			['/dev/ui', 'strict-origin-when-cross-origin']
		] as const) {
			const { response } = await run(routeId);
			expect(response?.headers.get('referrer-policy')).toBe(policy);
			expect(response?.headers.get('x-frame-options')).toBe('DENY');
		}
	});
});
