import { isActionFailure, isHttpError, isRedirect, type Cookies } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { SessionState } from '#lib/server/auth/session.js';
import { actions, load } from './+page.server.js';

const TOKEN = 'b2'.repeat(32);
const SESSION = 'c3'.repeat(32);
const url = new URL(`https://app.exemplo/convite?token=${TOKEN}`);

const invitation = {
	tenant: 'Ateliê Lume',
	invited_by: 'Ana',
	role: 'sales',
	email: 'bia@exemplo.com',
	has_account: false
};
const NO_SEAT =
	'A empresa está sem vagas. Fale com quem convidou você: este convite continua valendo até vencer.';
const signedIn = (email: string) =>
	({ kind: 'active', me: { email, tenants: [] } }) as unknown as SessionState;
const problem = (status: number, type: string) =>
	Response.json({ type, title: '', status }, { status });

function eventWith(response: Response, options: { session?: SessionState; body?: object } = {}) {
	const send = vi.fn<typeof fetch>(() => Promise.resolve(response));
	vi.stubGlobal('fetch', send);
	const cookies = { get: () => 'a1'.repeat(32), set: vi.fn() };
	const event = {
		url,
		locals: { session: options.session ?? { kind: 'anonymous' } },
		cookies: cookies as unknown as Cookies,
		getClientAddress: () => '203.0.113.9',
		request: new Request(url, {
			method: 'POST',
			body: new URLSearchParams({ ...options.body })
		})
	};
	return { event: event as never, send, cookies };
}

const settle = (value: unknown) => Promise.resolve(value).catch((cause: unknown) => cause);
const sent = async (send: ReturnType<typeof eventWith>['send']) => {
	const request = send.mock.calls[0]?.[0] as Request;
	return [new URL(request.url).pathname, (await request.json()) as unknown];
};
const joined = (status: number) =>
	Response.json(
		{ slug: 'atelie-lume' },
		{
			status,
			headers: { 'set-cookie': `__Host-sid=${SESSION}; Path=/; HttpOnly; Max-Age=2592000` }
		}
	);

afterEach(() => vi.unstubAllGlobals());

describe('abrir o convite', () => {
	it.each([
		['sem sessão', undefined, null],
		[
			'com o e-mail convidado',
			signedIn('Bia@Exemplo.com'),
			{ email: 'Bia@Exemplo.com', invited: true }
		],
		[
			'com outro e-mail',
			signedIn('caio@exemplo.com'),
			{ email: 'caio@exemplo.com', invited: false }
		]
	])('%s', async (_, session, account) => {
		const { event, send } = eventWith(Response.json(invitation), { session });
		const data = await load(event);
		expect(data).toMatchObject({ invitation, account });
		expect(await sent(send)).toEqual(['/v1/invitations/inspect', { token: TOKEN }]);
		// O link já está no endereço. Nos dados, ele iria parar também no HTML da página.
		expect(JSON.stringify(data)).not.toContain(TOKEN);
	});

	it('um link que não vale não é um erro do site', async () => {
		const { event } = eventWith(problem(404, 'invalid-link'));
		expect(await load(event)).toMatchObject({ invitation: null, account: null });
	});

	it('com a API fora do ar, a culpa não é do link', async () => {
		const { event } = eventWith(problem(503, 'overloaded'));
		expect(isHttpError(await settle(load(event)), 503)).toBe(true);
	});

	it('sem saber quem está conectado, não oferece criar outra conta', async () => {
		const { event } = eventWith(Response.json(invitation), { session: { kind: 'unavailable' } });
		expect(isHttpError(await settle(load(event)), 503)).toBe(true);
	});
});

describe('aceitar', () => {
	it('troca o cookie e entra na empresa', async () => {
		const { event, send, cookies } = eventWith(joined(200));
		const result = await settle(actions.aceitar(event));
		if (!isRedirect(result)) return expect.unreachable();
		expect(result.location).toBe('/t/atelie-lume');
		expect(cookies.set).toHaveBeenCalledWith('__Host-sid', SESSION, expect.anything());
		expect(await sent(send)).toEqual(['/v1/invitations/accept', { token: TOKEN }]);
	});

	it.each([
		[404, 'invalid-link', { invalidLink: true }],
		[409, 'invitation-other-email', { acceptError: 'Este convite é para outro e-mail.' }],
		[409, 'no-seat', { acceptError: NO_SEAT }]
	])('%i %s', async (status, type, data) => {
		const { event, cookies } = eventWith(problem(status, type));
		const result = await actions.aceitar(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect([result.status, result.data]).toEqual([status, data]);
		expect(cookies.set).not.toHaveBeenCalled();
	});

	it('sessão encerrada manda entrar e voltar para o convite', async () => {
		const { event } = eventWith(problem(401, 'unauthenticated'));
		const result = await settle(actions.aceitar(event));
		if (!isRedirect(result)) return expect.unreachable();
		expect(result.location).toBe(`/entrar?voltar=${encodeURIComponent(`/convite?token=${TOKEN}`)}`);
	});
});

describe('criar conta', () => {
	const body = { name: ' Bia Souza ', password: 'uma frase bem longa' };

	it('manda só o link, o nome e a senha, e entra na empresa', async () => {
		const { event, send, cookies } = eventWith(joined(201), { body });
		const result = await settle(actions['criar-conta'](event));
		if (!isRedirect(result)) return expect.unreachable();
		expect(result.location).toBe('/t/atelie-lume');
		expect(cookies.set).toHaveBeenCalledWith('__Host-sid', SESSION, expect.anything());
		expect(await sent(send)).toEqual([
			'/v1/invitations/signup',
			{ token: TOKEN, name: 'Bia Souza', password: 'uma frase bem longa' }
		]);
	});

	it('a senha recusada não volta para o navegador', async () => {
		const errors = [
			{ field: 'password', code: 'common_password', message: 'Esta senha é muito comum.' }
		];
		const response = Response.json({ type: 'validation', errors }, { status: 422 });
		const { event } = eventWith(response, { body });
		const result = await actions['criar-conta'](event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({
			form: { errors: { password: ['Esta senha é muito comum.'] } }
		});
		expect(JSON.stringify(result.data)).not.toContain(body.password);
	});

	it('sem vaga, o nome continua e a senha não volta', async () => {
		const { event, cookies } = eventWith(problem(409, 'no-seat'), { body });
		const result = await actions['criar-conta'](event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.status).toBe(409);
		expect(result.data).toMatchObject({
			form: { data: { name: 'Bia Souza' }, message: { kind: 'error', text: NO_SEAT } }
		});
		expect(JSON.stringify(result.data)).not.toContain(body.password);
		expect(cookies.set).not.toHaveBeenCalled();
	});

	it('se a conta surgiu nesse meio-tempo, volta ao convite, que pede para entrar', async () => {
		const { event } = eventWith(problem(409, 'account-exists'), { body });
		const result = await settle(actions['criar-conta'](event));
		if (!isRedirect(result)) return expect.unreachable();
		expect(result.location).toBe(`/convite?token=${TOKEN}`);
	});
});
