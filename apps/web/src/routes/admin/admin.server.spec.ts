import { isActionFailure, isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { PLANS, TEAM } from '#lib/features/billing/plan.fixture.js';
import {
	ADMIN,
	entryWith,
	pageOf,
	SUSPENDED,
	tenantWith
} from '#lib/features/platform/platform.fixture.js';
import { noContent, problem, serverEvent, thrown } from '../../test/server-event.js';
import * as layout from './+layout.server.js';
import * as list from './+page.server.js';
import * as tenant from './empresas/[slug=slug]/+page.server.js';
import * as login from './entrar/+page.server.js';
import * as records from './registros/+page.server.js';

const TOKEN = 'b2'.repeat(32);
const SET_COOKIE = `__Host-admin=${TOKEN}; Path=/; HttpOnly; Secure; SameSite=Strict; Max-Age=28800`;

type Respond = (request: Request) => Response;

/** Pedido a uma página de `/admin`. `respond` recebe só o que não é a conferência de quem pede. */
const at = (path: string, respond: Respond, body?: Record<string, string>) =>
	serverEvent(
		path,
		(request) => {
			const { pathname } = new URL(request.url);
			if (request.method === 'GET' && pathname === '/v1/admin/session') return Response.json(ADMIN);
			return pathname === '/v1/plans' ? Response.json(PLANS) : respond(request);
		},
		{ base: '/admin', body }
	);
const location = (cause: unknown) => isRedirect(cause) && `${cause.status} ${cause.location}`;

const PAGES = [
	['a lista', '?busca=ana&plano=x', list.load, '/admin?busca=ana&plano=x'],
	['uma empresa', '/empresas/atelie-lume', tenant.load, '/admin/empresas/atelie-lume'],
	['os registros', '/registros?pagina=2', records.load, '/admin/registros?pagina=2']
] as const;
const ACTIONS = [
	['trocar o plano', tenant.actions.plano],
	['suspender', tenant.actions.suspender],
	['reativar', tenant.actions.reativar],
	['entrar', login.actions.entrar],
	['sair', login.actions.sair]
] as const;

afterEach(() => vi.unstubAllGlobals());

describe('quem não administra', () => {
	it('não passa do layout: a página não existe', async () => {
		const { event } = serverEvent('', () => problem(404, 'not-found'), { base: '/admin' });
		// O texto vai escrito na página: outro a deixaria diferente da de um endereço inventado.
		expect(await thrown(layout.load(event))).toMatchObject({
			status: 404,
			body: { message: 'Not Found' }
		});
	});

	it.each(PAGES)('%s: 404', async (_, path, load) => {
		const { event } = serverEvent(path, () => problem(404, 'not-found'), { base: '/admin' });
		expect(isHttpError(await thrown(load(event)), 404)).toBe(true);
	});

	it.each(ACTIONS)('%s: 404, sem dizer o que falta no formulário', async (_, action) => {
		const { event, sent } = serverEvent('', () => problem(404, 'not-found'), { base: '/admin' });
		expect(isHttpError(await thrown(action(event)), 404)).toBe(true);
		expect(await sent()).toEqual([['GET', '/v1/admin/session', null]]);
	});
});

describe('sem a senha, ou depois de vencer', () => {
	const refuse = () => problem(401, 'admin-session-required');

	it.each(PAGES)('%s manda digitar a senha, e volta para lá', async (_, path, load, back) => {
		const cause = await thrown(load(at(path, refuse).event));
		expect(location(cause)).toBe(
			`303 /admin/entrar?${new URLSearchParams({ voltar: back }).toString()}`
		);
	});

	it('uma ação também, sem repetir o nome dela no endereço', async () => {
		const { event } = at('/empresas/atelie-lume?/reativar', refuse);
		expect(location(await thrown(tenant.actions.reativar(event)))).toBe(
			'303 /admin/entrar?voltar=%2Fadmin%2Fempresas%2Fatelie-lume'
		);
	});

	it('com a API fora do ar, a página de erro', async () => {
		const { event } = at('', () => problem(503, 'overloaded'));
		expect(isHttpError(await thrown(list.load(event)), 503)).toBe(true);
	});
});

describe('/admin/entrar', () => {
	const enter = (respond: Respond, path = '/entrar', password = 'senha certa aqui') => {
		const all = at(path, respond, { password });
		return { ...all, result: thrown(login.actions.entrar(all.event)) };
	};
	const opened = () => new Response(null, { status: 204, headers: { 'set-cookie': SET_COOKIE } });

	it('guarda o cookie e volta para onde a pessoa ia', async () => {
		const { cookies, result, sent } = enter(opened, '/entrar?voltar=/admin/registros');
		expect(location(await result)).toBe('303 /admin/registros');
		expect((await sent()).at(-1)).toEqual([
			'POST',
			'/v1/admin/session',
			{ password: 'senha certa aqui' }
		]);
		expect(cookies.set).toHaveBeenCalledExactlyOnceWith(
			'__Host-admin',
			TOKEN,
			expect.objectContaining({ sameSite: 'strict', httpOnly: true, secure: true })
		);
	});

	it('não leva a outro site', async () => {
		const { result } = enter(opened, '/entrar?voltar=//evil.example');
		expect(location(await result)).toBe('303 /admin');
	});

	it.each([
		['senha errada', problem(401, 'invalid-credentials'), 401, 'Senha incorreta.'],
		['demais', problem(429, 'rate-limited'), 429, 'Tentativas demais. Tente de novo em 1 minuto.']
	])('%s: diz por quê, sem devolver a senha', async (_, response, status, text) => {
		const { event } = at('/entrar', () => response, { password: 'errada' });
		const result = await login.actions.entrar(event);
		expect(result).toMatchObject({
			status,
			data: { form: { data: { password: '' }, message: { text } } }
		});
	});

	it('vazia, nem pergunta à API', async () => {
		const { event, sent } = at('/entrar', noContent, { password: '' });
		expect(await login.actions.entrar(event)).toMatchObject({
			status: 422,
			data: { form: { errors: { password: ['Informe sua senha.'] } } }
		});
		expect(await sent()).toHaveLength(1);
	});

	it('já aberta, segue direto', async () => {
		const { event } = at('/entrar?voltar=/admin/registros', noContent);
		const withParent = {
			...(event as object),
			parent: () => Promise.resolve({ admin: ADMIN })
		} as never;
		expect(location(await thrown(login.load(withParent)))).toBe('303 /admin/registros');
	});

	it('sair fecha só a administração', async () => {
		const { cookies, event, sent } = at(
			'/entrar?/sair',
			() =>
				new Response(null, {
					status: 204,
					headers: { 'set-cookie': '__Host-admin=; Path=/; Max-Age=0' }
				})
		);
		expect(location(await thrown(login.actions.sair(event)))).toBe('303 /admin/entrar');
		expect((await sent()).at(-1)).toEqual(['DELETE', '/v1/admin/session', null]);
		expect(cookies.delete.mock.calls.map(([name]: unknown[]) => name)).toEqual(['__Host-admin']);
	});
});

describe('/admin', () => {
	it('busca e filtra só pelo que existe', async () => {
		const { event, sent } = at('?busca=+ana+&tipo=team&situacao=suspended&pagina=3', () =>
			Response.json(pageOf([SUSPENDED]))
		);
		expect(await list.load(event)).toMatchObject({ tenants: { items: [SUSPENDED] }, plans: PLANS });
		expect((await sent()).at(-1)![1]).toBe(
			'/v1/admin/tenants?q=ana&plan=team&state=suspended&page=3'
		);
	});

	it('um filtro inventado é ignorado', async () => {
		const { event, sent } = at('?tipo=ouro&situacao=x&pagina=-1', () => Response.json(pageOf([])));
		await list.load(event);
		expect((await sent()).at(-1)![1]).toBe('/v1/admin/tenants?page=1');
	});
});

describe('/admin/empresas/[slug]', () => {
	const PATH = '/empresas/atelie-lume';

	it('abre com o motivo salvo e o endereço em branco', async () => {
		const { event } = at(PATH, () => Response.json(SUSPENDED));
		expect(await tenant.load(event)).toMatchObject({
			tenant: SUSPENDED,
			suspensionForm: { data: { reason: 'court_order', address: '' } }
		});
	});

	it('troca o plano na hora', async () => {
		const { event, sent } = at(PATH, () => Response.json(tenantWith({ plan: TEAM })), {
			plan: 'team'
		});
		expect(await tenant.actions.plano(event)).toHaveProperty(
			'notice.text',
			'A empresa está no plano Equipe.'
		);
		expect((await sent()).at(-1)).toEqual([
			'PUT',
			'/v1/admin/tenants/atelie-lume/plan',
			{ plan: 'team' }
		]);
	});

	it('sem o plano no envio, recusa sem chamar', async () => {
		const { event, sent } = at(PATH, noContent);
		expect(isActionFailure(await tenant.actions.plano(event))).toBe(true);
		expect(await sent()).toHaveLength(1);
	});

	it('suspende com o motivo e o endereço certo', async () => {
		const { event, sent } = at(PATH, noContent, { reason: 'abuse', address: ' atelie-lume ' });
		expect(await tenant.actions.suspender(event)).toMatchObject({
			form: { valid: true, message: { kind: 'success' } }
		});
		expect((await sent()).at(-1)).toEqual([
			'PUT',
			'/v1/admin/tenants/atelie-lume/suspension',
			{ reason: 'abuse' }
		]);
	});

	it.each([
		['sem motivo', { reason: '', address: 'atelie-lume' }, { reason: ['Escolha o motivo.'] }],
		[
			'motivo inventado',
			{ reason: 'raiva', address: 'atelie-lume' },
			{ reason: [expect.any(String)] as unknown }
		],
		['outro endereço', { reason: 'abuse', address: 'outra' }, { address: ['Digite atelie-lume.'] }],
		['vazio', { reason: 'abuse', address: '' }, { address: ['Digite atelie-lume.'] }]
	])('%s: não suspende', async (_, body, errors) => {
		const { event, sent } = at(PATH, noContent, body);
		expect(await tenant.actions.suspender(event)).toMatchObject({
			status: 422,
			data: { form: { errors } }
		});
		expect(await sent()).toHaveLength(1);
	});

	it('reativa', async () => {
		const { event, sent } = at(PATH, noContent);
		expect(await tenant.actions.reativar(event)).toHaveProperty('notice.text', 'Empresa reativada');
		expect((await sent()).at(-1)!.slice(0, 2)).toEqual([
			'DELETE',
			'/v1/admin/tenants/atelie-lume/suspension'
		]);
	});
});

describe('/admin/registros', () => {
	it('abre a página pedida', async () => {
		const audit = pageOf([entryWith()], { page: 2, total: 26 });
		const { event, sent } = at('/registros?pagina=2', () => Response.json(audit));
		expect(await records.load(event)).toEqual({ audit });
		expect((await sent()).at(-1)![1]).toBe('/v1/admin/audit?page=2');
	});
});
