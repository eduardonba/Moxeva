import { isActionFailure, isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { publicProposal } from '#lib/features/proposals/proposal.fixture.js';
import { problem, serverEvent, thrown } from '../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const TOKEN = 'a/b?c='.padEnd(43, 'x');

function visit(respond: Parameters<typeof serverEvent>[1], body?: Record<string, string>) {
	const { event, send } = serverEvent('', respond, { body });
	Object.assign(event as object, { params: { token: TOKEN } });
	/** Endereço e corpo de cada chamada. */
	const sent = () =>
		Promise.all(
			send.mock.calls.map(async ([request]) => [request.url, await request.json()] as unknown[])
		);
	return { event, sent };
}
const httpError = async (value: unknown) => {
	const cause = await thrown(value);
	return isHttpError(cause) ? [cause.status, cause.body.message] : cause;
};

afterEach(() => vi.unstubAllGlobals());

describe('abrir', () => {
	it('o token vai no corpo, e nunca no endereço da API', async () => {
		const { event, sent } = visit(() => Response.json(publicProposal()));
		expect(await load(event)).toEqual({ proposal: publicProposal() });
		const [[url, body]] = await sent();
		expect(new URL(url as string).pathname).toBe('/v1/public/proposals/open');
		expect(url).not.toContain(encodeURIComponent(TOKEN));
		expect(body).toEqual({ token: TOKEN });
	});

	it.each([
		[problem(404, 'invalid-link'), 404, 'Peça um novo para quem enviou a proposta.'],
		[
			problem(503, 'overloaded'),
			503,
			'Não foi possível abrir a proposta agora. Tente de novo em alguns instantes.'
		],
		[
			Response.json(
				{ type: 'rate-limited', title: '', status: 429 },
				{ status: 429, headers: { 'retry-after': '61' } }
			),
			429,
			'Tentativas demais. Tente de novo em 2 minutos.'
		]
	])('recusa %#: status %s com o texto próprio', async (response, status, text) => {
		const { event } = visit(() => response);
		expect(await httpError(load(event))).toEqual([status, text]);
	});
});

const typed = { name: 'Maria Souza', note: 'Achei caro' };

describe('responder', () => {
	it.each([
		['aprovar', { decision: 'approved', name: 'Maria Souza', note: null }],
		['recusar', { decision: 'rejected', name: 'Maria Souza', note: 'Achei caro' }]
	] as const)('%s volta para a página, sem reenviar ao recarregar', async (name, answer) => {
		const { event, sent } = visit(() => Response.json(publicProposal()), typed);
		const outcome = await thrown(actions[name](event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			`/p/${encodeURIComponent(TOKEN)}`
		]);
		expect(await sent()).toEqual([
			[expect.stringMatching(/\/v1\/public\/proposals\/answer$/), { token: TOKEN, ...answer }]
		]);
	});

	it('já respondida, talvez pelo primeiro toque: mostra a resposta que valeu', async () => {
		const { event } = visit(() => problem(409, 'already-answered'), typed);
		expect(isRedirect(await thrown(actions.aprovar(event)))).toBe(true);
	});

	it('o link deixou de valer: diz que nada foi registrado', async () => {
		const { event } = visit(() => problem(404, 'invalid-link'), typed);
		expect(await httpError(actions.aprovar(event))).toEqual([
			404,
			'Sua resposta não foi registrada. Peça um link novo para quem enviou a proposta.'
		]);
	});

	it('o link deixou de valer depois de um envio sem retorno: não garante que nada foi registrado', async () => {
		const { event } = visit(() => problem(404, 'invalid-link'), { ...typed, retry: '1' });
		expect(await httpError(actions.aprovar(event))).toEqual([
			404,
			'Não foi possível confirmar se a sua resposta foi registrada. Fale com quem enviou a proposta.'
		]);
	});

	it('a dúvida continua se o envio seguinte for recusado por outro motivo', async () => {
		const { event } = visit(() => problem(429, 'rate-limited'), { ...typed, retry: '1' });
		const result = await actions.recusar(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({ unconfirmed: true });
	});

	it.each([
		[
			'nome vazio',
			problem(422, 'validation', {
				errors: [{ field: 'name', code: 'required', message: 'Informe seu nome.' }]
			}),
			422,
			{ errors: { name: 'Informe seu nome.' } }
		],
		['venceu', problem(409, 'proposal-expired'), 409, { late: true }],
		['é da empresa', problem(403, 'member-view'), 403, {}],
		[
			'API fora do ar, e a resposta pode ter sido gravada',
			problem(503, 'overloaded'),
			503,
			{
				message:
					'Não foi possível confirmar se a resposta chegou. Toque de novo: ela só vale uma vez.',
				unconfirmed: true
			}
		],
		[
			'tentativas demais',
			problem(429, 'rate-limited'),
			429,
			{ message: 'Tentativas demais. Tente de novo em 1 minuto.' }
		]
	])('%s: mantém o que foi digitado', async (_, response, status, data) => {
		const { event } = visit(() => response, typed);
		const result = await actions.recusar(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.status).toBe(status);
		expect(result.data).toEqual({ ...typed, ...data });
	});
});
