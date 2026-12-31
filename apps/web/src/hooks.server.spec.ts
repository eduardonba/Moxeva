import { isRedirect, type RequestEvent } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Handle } from '@sveltejs/kit/hooks';
import { ADMIN_GATE } from '#lib/config/admin-gate.js';
import { handle } from './hooks.server.js';

type Resolve = Parameters<Handle>[0]['resolve'];

const TOKEN = 'a1'.repeat(32);
const ME = {
	id: '0190a5b0-0000-7000-8000-000000000000',
	name: 'Ana',
	email: 'ana@x.com',
	tenants: [{ slug: 'atelie-lume', name: 'Ateliê Lume', role: 'owner', suspended: false }],
	last_tenant: null
};

afterEach(() => vi.unstubAllGlobals());

async function run(
	routeId: string | null,
	options: {
		path?: string;
		signedIn?: boolean;
		admin?: boolean;
		internal?: boolean;
		theme?: string;
		status?: number;
	} = {}
) {
	const locals = {} as App.Locals;
	const url = new URL(`https://app.exemplo${options.path ?? '/conta'}`);
	const event = {
		cookies: {
			get: (name: string) => {
				if (name === 'moxeva-theme') return options.theme;
				return (name === '__Host-admin' ? options.admin : options.signedIn) ? TOKEN : undefined;
			},
			delete: vi.fn()
		},
		getClientAddress: () => '203.0.113.9',
		isSubRequest: options.internal ?? false,
		locals,
		request: new Request(url),
		route: { id: routeId },
		url
	} as unknown as RequestEvent;
	const resolve = vi.fn<Resolve>(async (_event, { transformPageChunk } = {}) => {
		const html = '<html data-theme="%moxeva.theme%"></html>';
		return new Response(await transformPageChunk?.({ html, done: true }), {
			status: options.status
		});
	});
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

	it('a administração responde como um endereço que não existe, e nada dela fica em cache', async () => {
		const fetchFn = stubApi(() => Promise.resolve(Response.json(ME)));
		const headers = async (routeId: string | null, status: number) => {
			const { response } = await run(routeId, { signedIn: true, status });
			return Object.fromEntries(response!.headers);
		};
		expect(await headers('/admin', 404)).toEqual(await headers(null, 404));
		for (const status of [200, 404]) {
			const { 'cache-control': cache } = await headers('/admin/empresas/[slug=slug]', status);
			expect(cache).toBe('private, no-store');
		}
		// Quem diz se a pessoa administra é a API, na carga da página.
		expect(fetchFn).not.toHaveBeenCalled();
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

	it.each([200, 404])(
		'a página do cliente (%i) não fica em cache, em busca nem no Referer',
		async (status) => {
			const fetchFn = stubApi(() => Promise.resolve(Response.json(ME)));
			for (const path of ['/p/segredo', '/p/segredo/__data.json']) {
				const { response, locals } = await run('/p/[token]', {
					path,
					status,
					signedIn: true,
					theme: 'dark'
				});
				expect(response?.status).toBe(status);
				expect(response?.headers.get('cache-control')).toBe('private, no-store');
				expect(response?.headers.get('referrer-policy')).toBe('strict-origin');
				expect(response?.headers.get('x-robots-tag')).toBe('noindex, nofollow');
				// Sempre clara, como um papel, seja qual for o tema de quem abre.
				expect(await response?.text()).toContain('data-theme="light"');
				expect(locals.session).toEqual({ kind: 'anonymous' });
			}
			expect(fetchFn).not.toHaveBeenCalled();
		}
	);

	it('nas outras páginas vale o tema escolhido, e a busca não é proibida', async () => {
		const { response } = await run('/', { theme: 'dark' });
		expect(await response?.text()).toContain('data-theme="dark"');
		expect(response?.headers.has('x-robots-tag')).toBe(false);
	});
});

describe('se a administração existe para quem pede', () => {
	const gate = { path: ADMIN_GATE, internal: true, signedIn: true };
	const answer = (status: number) => stubApi(() => Promise.resolve(Response.json({}, { status })));

	it.each([
		['administra', 200, false, 204],
		['administra, sem a senha', 200, true, 204],
		['não administra', 404, false, 404],
		['perdeu o acesso', 404, true, 404],
		['a API falhou, e a senha nunca foi digitada', 503, false, 404],
		['passou do limite, e a senha nunca foi digitada', 429, false, 404],
		['a API falhou no meio do trabalho', 503, true, 204]
	])('%s', async (_, status, admin, expected) => {
		answer(status);
		const { response, resolve } = await run(null, { ...gate, admin });
		expect(response?.status).toBe(expected);
		expect(resolve).not.toHaveBeenCalled();
	});

	it('sem conta, não gasta um pedido à API', async () => {
		const fetchFn = answer(200);
		const { response } = await run(null, { ...gate, signedIn: false, admin: true });
		expect(response?.status).toBe(404);
		expect(fetchFn).not.toHaveBeenCalled();
	});

	it('de fora, a pergunta é um endereço como outro qualquer', async () => {
		const fetchFn = answer(200);
		const { resolve } = await run(null, { ...gate, internal: false, status: 404 });
		expect(resolve).toHaveBeenCalled();
		expect(fetchFn).not.toHaveBeenCalled();
	});
});
