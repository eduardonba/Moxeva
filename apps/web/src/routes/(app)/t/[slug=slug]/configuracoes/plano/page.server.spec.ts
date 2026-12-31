import { isActionFailure, isHttpError } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
	FREE,
	PLANS,
	PROFESSIONAL,
	subscriptionTo,
	TEAM
} from '#lib/features/billing/plan.fixture.js';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { noContent, problem, serverEvent, thrown } from '../../../../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const PATH = '/configuracoes/plano';
const subscription = subscriptionTo(FREE, { members: 2 });
const answer = (request: Request) =>
	Response.json(request.url.endsWith('/v1/plans') ? PLANS : subscription);
const data = (result: unknown) => (isActionFailure(result) ? result.data : result);

afterEach(() => vi.unstubAllGlobals());

describe('carga', () => {
	it('abre para qualquer função, com os planos e o uso', async () => {
		const { event, sent } = serverEvent(PATH, answer);
		expect(await load(event)).toEqual({ plans: PLANS, subscription });
		expect((await sent()).map(([, path]) => path)).toEqual(['/v1/plans', '/subscription']);
	});

	it.each([
		['empresa alheia ou inexistente', 404, 'not-found', 404],
		['API fora do ar', 503, 'overloaded', 503]
	])('%s: página de erro', async (_, status, type, expected) => {
		const { event } = serverEvent(PATH, (request) =>
			request.url.endsWith('/subscription') ? problem(status, type) : answer(request)
		);
		expect(isHttpError(await thrown(load(event)), expected)).toBe(true);
	});
});

describe('subir', () => {
	it('troca na hora', async () => {
		const { event, sent } = serverEvent(PATH, () => Response.json(subscriptionTo(PROFESSIONAL)), {
			body: { plan: 'professional' }
		});
		expect(await actions.subir(event)).toEqual({
			place: 'plano',
			notice: { kind: 'success', text: 'A empresa está no plano Profissional.' }
		});
		expect(await sent()).toEqual([['PUT', '/subscription', { plan: 'professional' }]]);
	});

	it('se outro Dono subiu mais antes, diz que a troca ficou marcada', async () => {
		const { event } = serverEvent(
			PATH,
			() => Response.json(subscriptionTo(TEAM, {}, PROFESSIONAL)),
			{ body: { plan: 'professional' } }
		);
		expect(await actions.subir(event)).toHaveProperty(
			'notice.text',
			'Troca marcada: a empresa passa ao Profissional em 01/02/2027.'
		);
	});

	it('quem não é Dono recebe a recusa da API', async () => {
		const { event } = serverEvent(PATH, () => problem(403, 'forbidden'), {
			body: { plan: 'team' }
		});
		const result = await actions.subir(event);
		expect(isActionFailure(result) && result.status).toBe(403);
		expect(data(result)).toHaveProperty('notice.kind', 'error');
	});

	it('plano que não existe: a mensagem da API', async () => {
		const errors = [{ field: 'plan', code: 'unknown', message: 'Escolha um plano da lista.' }];
		const { event } = serverEvent(PATH, () => problem(422, 'validation', { errors }), {
			body: { plan: 'outro' }
		});
		expect(data(await actions.subir(event))).toHaveProperty(
			'notice.text',
			'Escolha um plano da lista.'
		);
	});
});

describe('descer', () => {
	it('sem confirmar, pergunta na página e não chama a API', async () => {
		const { event, send } = serverEvent(PATH, answer, { body: { plan: 'free' } });
		expect(await actions.descer(event)).toEqual({ place: 'plano', confirming: 'free' });
		expect(send).not.toHaveBeenCalled();
	});

	it('confirmado, marca a troca', async () => {
		const { event, sent } = serverEvent(PATH, () => Response.json(subscriptionTo(TEAM, {}, FREE)), {
			body: { plan: 'free', confirmado: 'sim' }
		});
		expect(await actions.descer(event)).toHaveProperty(
			'notice.text',
			'Troca marcada: a empresa passa ao Grátis em 01/02/2027.'
		);
		expect(await sent()).toEqual([['PUT', '/subscription', { plan: 'free' }]]);
	});
});

it.each(['subir', 'descer'] as const)('%s sem dizer o plano nem chega à API', async (name) => {
	const { event, send } = serverEvent(PATH, answer, { body: { confirmado: 'sim' } });
	const result = await actions[name](event);
	expect(isActionFailure(result) && result.status).toBe(400);
	expect(data(result)).toHaveProperty('notice.text', UNAVAILABLE_MESSAGE);
	expect(send).not.toHaveBeenCalled();
});

describe('desistir', () => {
	const giveUp = (read: () => Response) =>
		serverEvent(PATH, (request) => (request.method === 'DELETE' ? noContent() : read()));

	it.each([
		['tira a troca marcada', TEAM, 'Equipe'],
		['com a troca já valendo, diz o plano em que a empresa ficou', FREE, 'Grátis']
	])('%s', async (_, plan, name) => {
		const { event, sent } = giveUp(() => Response.json(subscriptionTo(plan)));
		expect(await actions.desistir(event)).toHaveProperty(
			'notice.text',
			`Não há troca de plano marcada. A empresa está no plano ${name}.`
		);
		expect((await sent()).map(([method, path]) => [method, path])).toEqual([
			['DELETE', '/subscription/next'],
			['GET', '/subscription']
		]);
	});

	it('sem conseguir ler o plano depois, não inventa um', async () => {
		const { event } = giveUp(() => problem(503, 'overloaded'));
		expect(await actions.desistir(event)).toHaveProperty(
			'notice.text',
			'Não há troca de plano marcada.'
		);
	});

	it('quem não é Dono recebe a recusa da API', async () => {
		const { event } = serverEvent(PATH, () => problem(403, 'forbidden'));
		const result = await actions.desistir(event);
		expect(isActionFailure(result) && result.status).toBe(403);
	});
});
