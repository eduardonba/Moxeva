import { isActionFailure, isHttpError, type Cookies } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { actions, load } from './+page.server.js';

const ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';
const PATH = '/v1/t/atelie-lume';
const members = { items: [], page: 1, page_size: 25, total: 0, assignable_roles: ['viewer'] };

function eventWith(
	respond: (path: string) => Response,
	options: {
		search?: string;
		permissions?: string[];
		suspension?: object;
		body?: Record<string, string>;
	} = {}
) {
	const url = new URL(`https://app.exemplo/t/atelie-lume/membros${options.search ?? ''}`);
	const send = vi.fn((request: Request) => {
		const { pathname, search } = new URL(request.url);
		return Promise.resolve(respond(pathname + search));
	});
	vi.stubGlobal('fetch', send);
	const event = {
		url,
		params: { slug: 'atelie-lume' },
		parent: () =>
			Promise.resolve({
				tenant: {
					permissions: options.permissions ?? ['members.read'],
					suspension: options.suspension ?? null
				}
			}),
		cookies: { get: () => 'a1'.repeat(32) } as unknown as Cookies,
		getClientAddress: () => '203.0.113.9',
		request: new Request(url, { method: 'POST', body: new URLSearchParams(options.body) })
	};
	const sent = async () => {
		const request = send.mock.calls[0][0];
		const text = await request.text();
		return [
			request.method,
			new URL(request.url).pathname,
			text ? (JSON.parse(text) as unknown) : null
		];
	};
	return { event: event as never, send, sent };
}

const problem = (status: number, type: string, more = {}) =>
	Response.json({ type, title: '', status, ...more }, { status });
const lists = (path: string) => Response.json(path.includes('/members') ? members : []);
const caught = (value: unknown) => Promise.resolve(value).catch((cause: unknown) => cause);

afterEach(() => vi.unstubAllGlobals());

describe('carga', () => {
	it('sem members.read é 403, sem pedir as listas', async () => {
		const { event, send } = eventWith(lists, { permissions: ['tenant.update'] });
		expect(isHttpError(await caught(load(event)), 403)).toBe(true);
		expect(send).not.toHaveBeenCalled();
	});

	it('traz as duas listas e o formulário, que começa em Leitura', async () => {
		const { event } = eventWith(lists);
		expect(await load(event)).toMatchObject({
			members,
			invitations: [],
			form: { data: { email: '', role: 'viewer' } }
		});
	});

	it('com a empresa suspensa, ninguém é gerenciável', async () => {
		const respond = (path: string) => {
			const item = { id: ID, manageable: true };
			return Response.json(path.includes('/members') ? { ...members, items: [item] } : [item]);
		};
		for (const suspension of [undefined, { since: '2027-01-12T15:00:00Z', reason: null }]) {
			const manageable = !suspension;
			expect(await load(eventWith(respond, { suspension }).event)).toMatchObject({
				members: { items: [{ manageable }] },
				invitations: [{ manageable }]
			});
		}
	});

	it.each([
		['', 1],
		['?pagina=3', 3],
		['?pagina=0', 1],
		['?pagina=-2', 1],
		['?pagina=abc', 1],
		['?pagina=99999999999999999999', 1]
	])('endereço %s pede a página %i', async (search, page) => {
		const { event, send } = eventWith(lists, { search });
		await load(event);
		const urls = send.mock.calls.map(([request]) => new URL(request.url));
		const asked = urls.find(({ pathname }) => pathname.endsWith('/members'))!;
		expect(asked.searchParams.get('page')).toBe(String(page));
	});

	it('se uma das listas falha, não finge que ela está vazia', async () => {
		const { event } = eventWith((path) =>
			path.includes('/invitations') ? problem(503, 'overloaded') : lists(path)
		);
		expect(isHttpError(await caught(load(event)), 503)).toBe(true);
	});
});

describe('convidar', () => {
	const body = { email: ' bia@exemplo.com ', role: 'sales' };

	it('envia, limpa o e-mail e confirma o endereço', async () => {
		const { event, sent } = eventWith(() => Response.json({}, { status: 201 }), { body });
		expect(await actions.convidar(event)).toMatchObject({
			form: {
				data: { email: '', role: 'sales' },
				message: { kind: 'success', text: 'Convite enviado para bia@exemplo.com' }
			}
		});
		expect(await sent()).toEqual([
			'POST',
			`${PATH}/invitations`,
			{ email: 'bia@exemplo.com', role: 'sales' }
		]);
	});

	it('quem já participa aparece no campo do e-mail', async () => {
		const message = 'Esta pessoa já participa da empresa.';
		const errors = [{ field: 'email', code: 'already_member', message }];
		const { event } = eventWith(() => problem(422, 'validation', { errors }), { body });
		const result = await actions.convidar(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({ form: { errors: { email: [message] } } });
	});

	it('uma função inventada nem chega à API', async () => {
		const { event, send } = eventWith(lists, { body: { ...body, role: 'chefe' } });
		expect(isActionFailure(await actions.convidar(event))).toBe(true);
		expect(send).not.toHaveBeenCalled();
	});
});

describe('ações das listas', () => {
	const cases = [
		['reenviar', {}, 'POST', `${PATH}/invitations/${ID}/resend`, null, 'convites'],
		['cancelar', {}, 'DELETE', `${PATH}/invitations/${ID}`, null, 'convites'],
		['funcao', { role: 'admin' }, 'PATCH', `${PATH}/members/${ID}`, { role: 'admin' }, 'pessoas'],
		['remover', {}, 'DELETE', `${PATH}/members/${ID}`, null, 'pessoas']
	] as const;

	it.each(cases)('%s chama a rota certa', async (name, fields, method, path, body, place) => {
		const { event, sent } = eventWith(() => new Response(null, { status: 204 }), {
			body: { id: ID, ...fields }
		});
		expect(await actions[name](event)).toMatchObject({ place, notice: { kind: 'success' } });
		expect(await sent()).toEqual([method, path, body]);
	});

	it.each(cases)('%s mostra a recusa na lista dela', async (name, fields, ...rest) => {
		const { event } = eventWith(() => problem(403, 'forbidden'), { body: { id: ID, ...fields } });
		const result = await actions[name](event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toEqual({
			place: rest[3],
			notice: { kind: 'error', text: 'Sua função nesta empresa não permite fazer isso.' }
		});
	});

	it.each(cases)('%s com identificador inventado nem chega à API', async (name, fields) => {
		const { event, send } = eventWith(lists, { body: { id: '..', ...fields } });
		expect(isActionFailure(await actions[name](event))).toBe(true);
		expect(send).not.toHaveBeenCalled();
	});
});
