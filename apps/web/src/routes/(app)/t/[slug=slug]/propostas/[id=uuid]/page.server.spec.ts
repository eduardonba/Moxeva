import { isActionFailure, isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FREE, subscriptionTo } from '#lib/features/billing/plan.fixture.js';
import {
	answer,
	BUDGET_ID,
	proposal,
	PROPOSAL_ID
} from '#lib/features/proposals/proposal.fixture.js';
import { CONFIRMED } from '#lib/utils/action.js';
import { noContent, problem, serverEvent, thrown } from '../../../../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const PAGE = `/propostas/${PROPOSAL_ID}`;
const ROUTE = `/proposals/${PROPOSAL_ID}`;
const DRAFT_ID = '01a29fd5-236a-75ed-9575-d0b687496ed7';
const LINK = { url: 'https://app.exemplo/p/segredo' };
const write = ['proposals.write'];

type Options = NonNullable<Parameters<typeof serverEvent>[2]>;
const at = (respond: Parameters<typeof serverEvent>[1], options: Options = {}) =>
	serverEvent(PAGE, respond, { id: PROPOSAL_ID, permissions: write, ...options });
const pathOf = (request: Request) => new URL(request.url).pathname;

afterEach(() => vi.unstubAllGlobals());

describe('abrir uma proposta', () => {
	it('num rascunho, traz o formulário e não pede link', async () => {
		const saved = proposal({ intro: 'Olá' });
		const { event, sent } = at((request) =>
			Response.json(pathOf(request).endsWith('/subscription') ? subscriptionTo(FREE) : saved)
		);
		const data = await load(event);
		expect(data).toMatchObject({
			proposal: saved,
			form: { data: { title: 'Reforma da loja', intro: 'Olá', terms: '', revision: 2 } },
			link: undefined,
			next: undefined
		});
		expect(await sent()).toEqual([
			['GET', ROUTE, null],
			['GET', '/subscription', null]
		]);
	});

	it.each(['sent', 'viewed', 'approved', 'rejected'] as const)(
		'%s: traz o link para quem pode mandar',
		async (state) => {
			const { event } = at((request) =>
				Response.json(
					pathOf(request).endsWith('/link')
						? LINK
						: pathOf(request).includes('/budgets/')
							? { state: 'rejected', proposals: [] }
							: proposal({ state })
				)
			);
			expect(await load(event)).toMatchObject({ link: LINK, form: undefined });
		}
	);

	it('quem só lê não recebe o link nem o formulário, e o site nem pede', async () => {
		for (const state of ['draft', 'sent', 'rejected'] as const) {
			const { event, sent } = at(() => Response.json(proposal({ state })), { permissions: [] });
			const data = await load(event);
			expect(data).toMatchObject({ form: undefined, link: undefined, next: undefined });
			expect(await sent()).toEqual([['GET', ROUTE, null]]);
		}
	});

	it('link feito com outra chave: diz que continua valendo', async () => {
		const { event } = at((request) =>
			pathOf(request).endsWith('/link')
				? problem(409, 'link-key-changed')
				: Response.json(proposal({ state: 'sent' }))
		);
		expect(await load(event)).toHaveProperty(
			'link.message',
			'Este link continua funcionando para o cliente, mas não dá mais para copiá-lo. Troque o link para ter um novo.'
		);
	});

	it('cancelada entre um pedido e outro: abre sem link', async () => {
		const { event } = at((request) =>
			pathOf(request).endsWith('/link')
				? problem(409, 'proposal-closed')
				: Response.json(proposal({ state: 'sent' }))
		);
		expect(await load(event)).toHaveProperty('link', undefined);
	});

	it.each([
		['sem rascunho', 'rejected', [], { draft: null }],
		['com rascunho', 'rejected', [{ id: DRAFT_ID, state: 'draft' }], { draft: DRAFT_ID }],
		['com outra aprovada', 'approved', [], undefined]
	])('encerrada, %s', async (_, state, proposals, next) => {
		const { event, sent } = at((request) =>
			Response.json(
				pathOf(request).includes('/budgets/')
					? { state, proposals }
					: proposal({ state: 'expired', closed_at: '2026-12-25T02:59:59Z' })
			)
		);
		expect(await load(event)).toHaveProperty('next', next);
		expect(await sent()).toEqual([
			['GET', ROUTE, null],
			['GET', `/budgets/${BUDGET_ID}`, null]
		]);
	});

	it('o que não existe, ou é de outra empresa, é página não encontrada', async () => {
		const { event } = at(() => problem(404, 'not-found'));
		expect(isHttpError(await thrown(load(event)), 404)).toBe(true);
	});
});

const typed = {
	title: 'Reforma',
	intro: '',
	terms: 'Sinal de 50%',
	valid_until: '2027-01-10',
	revision: '2'
};
const failure = (result: unknown) => {
	if (!isActionFailure(result)) throw new Error('era para ser uma recusa');
	return { status: result.status, data: result.data as never };
};

describe('salvar o rascunho', () => {
	it('envia os campos com a revisão, e a nova passa a valer', async () => {
		const { event, sent } = at(() => Response.json(proposal({ title: 'Reforma', revision: 3 })), {
			body: typed
		});
		expect(await actions.salvar(event)).toMatchObject({
			form: { data: { revision: 3 }, message: { kind: 'success', text: 'Rascunho salvo' } }
		});
		expect(await sent()).toEqual([
			[
				'PUT',
				ROUTE,
				{
					revision: 2,
					proposal: {
						title: 'Reforma',
						intro: null,
						terms: 'Sinal de 50%',
						valid_until: '2027-01-10'
					}
				}
			]
		]);
	});

	it('alguém salvou antes: diz o que está salvo de diferente e passa a valer a revisão nova', async () => {
		const { event } = at(
			(request) =>
				request.method === 'PUT'
					? problem(409, 'stale')
					: Response.json(proposal({ title: 'Reforma', terms: 'À vista', revision: 5 })),
			{ body: { ...typed, valid_until: '2027-01-31' } }
		);
		const { status, data } = failure(await actions.salvar(event));
		expect(status).toBe(409);
		expect(data).toMatchObject({
			form: {
				data: { terms: 'Sinal de 50%', revision: 5 },
				message: { kind: 'stale', changes: [{ label: 'Condições', value: 'À vista' }] }
			}
		});
	});

	it('sem título não chega à API', async () => {
		const { event, sent } = at(noContent, { body: { ...typed, title: ' ' } });
		expect(failure(await actions.salvar(event)).data).toMatchObject({
			form: { errors: { title: ['Informe o título.'] } }
		});
		expect(await sent()).toEqual([]);
	});
});

describe('gerar o link', () => {
	const body = { revision: '2', budget_revision: '3', ...CONFIRMED };

	it('envia as revisões que a página mostrou, e o link não volta na resposta', async () => {
		const { event, sent } = at(() => Response.json(LINK), { body });
		const result = await actions.enviar(event);
		expect(result).toEqual({
			place: 'link',
			notice: { kind: 'success', text: 'Link gerado. Copie e mande para o cliente.' }
		});
		expect(await sent()).toEqual([['POST', `${ROUTE}/send`, { revision: 2, budget_revision: 3 }]]);
	});

	it('sem JavaScript, a pergunta leva as revisões que a pessoa conferiu, e não as de agora', async () => {
		const { event } = at(noContent, { body: { revision: '2', budget_revision: '3' } });
		expect(await actions.enviar(event)).toEqual({
			place: 'proposta',
			confirming: 'enviar',
			seen: { revision: '2', budget_revision: '3' }
		});
	});

	it.each([
		['alguma coisa mudou', { revision: 'x', budget_revision: '3' }],
		['falta uma', { revision: '2' }]
	])('revisões adulteradas (%s) valem como página velha', async (_, revisions) => {
		const { event, sent } = at(noContent, { body: { ...revisions, ...CONFIRMED } });
		expect(failure(await actions.enviar(event))).toMatchObject({ status: 409 });
		expect(await sent()).toEqual([]);
	});

	it('alguma coisa mudou desde que a página abriu', async () => {
		const { event } = at(() => problem(409, 'stale'), { body });
		expect(failure(await actions.enviar(event))).toEqual({
			status: 409,
			data: {
				place: 'envio',
				refused: {
					text: 'O orçamento ou a proposta mudou depois que você abriu esta página. Confira de novo antes de gerar o link.'
				}
			}
		});
	});

	it('outra versão acabou de ser aprovada: diz qual e leva até ela', async () => {
		const approved = { id: DRAFT_ID, version: 1, state: 'approved' };
		const { event } = at(
			(request) =>
				request.method === 'POST'
					? problem(409, 'already-approved')
					: pathOf(request).includes('/budgets/')
						? Response.json({ proposals: [approved, { id: PROPOSAL_ID, version: 2 }] })
						: Response.json(proposal({ version: 2 })),
			{ body }
		);
		expect(failure(await actions.enviar(event)).data).toEqual({
			place: 'envio',
			refused: {
				text: 'A versão 1 acabou de ser aprovada. Não dá para enviar outra.',
				approved: DRAFT_ID
			}
		});
	});

	it('o que falta para enviar: a validade volta no campo, e os itens levam ao orçamento', async () => {
		const errors = [
			{ field: 'items', code: 'required', message: 'Adicione pelo menos um item ao orçamento.' },
			{ field: 'valid_until', code: 'past', message: 'A validade já passou.' }
		];
		const { event } = at(() => problem(422, 'validation', { errors }), { body });
		expect(failure(await actions.enviar(event))).toEqual({
			status: 422,
			data: {
				place: 'envio',
				refused: {
					text: 'Adicione pelo menos um item ao orçamento. A validade já passou.',
					items: true,
					date: 'A validade já passou.'
				}
			}
		});
	});
});

describe('o resto', () => {
	it.each([
		['enviar', {}, undefined],
		['excluir', {}, undefined],
		['trocar-link', {}, undefined],
		['cancelar', {}, undefined],
		[
			'responder',
			{ decision: 'rejected', note: 'Achou caro' },
			{ decision: 'rejected', note: 'Achou caro' }
		]
	] as const)('%s sem confirmar não faz nada: a página pergunta', async (name, body, typed) => {
		const { event, sent } = at(noContent, { body });
		const result = await actions[name](event);
		expect(result).toMatchObject({ place: 'proposta', confirming: name });
		if (typed) expect(result).toHaveProperty('typed', typed);
		expect(await sent()).toEqual([]);
	});

	it('excluir volta para a lista, que confirma', async () => {
		const { event, sent } = at(noContent, { body: CONFIRMED });
		const outcome = await thrown(actions.excluir(event));
		expect(isRedirect(outcome) && outcome.location).toBe('/t/atelie-lume/propostas?excluido=1');
		expect(await sent()).toEqual([['DELETE', ROUTE, null]]);
	});

	it('trocar o link não devolve o endereço: a página o pede de novo', async () => {
		const { event, sent } = at(() => Response.json(LINK), { body: CONFIRMED });
		expect(await actions['trocar-link'](event)).toEqual({
			place: 'link',
			notice: { kind: 'success', text: 'Link trocado. Mande o novo ao cliente.' }
		});
		expect(await sent()).toEqual([['POST', `${ROUTE}/link`, null]]);
	});

	it('cancelar', async () => {
		const { event, sent } = at(noContent, { body: CONFIRMED });
		expect(await actions.cancelar(event)).toMatchObject({
			notice: { kind: 'success', text: 'Proposta cancelada' }
		});
		expect(await sent()).toEqual([['POST', `${ROUTE}/cancel`, null]]);
	});

	it.each([
		['Achou caro', 'Achou caro'],
		['  ', null]
	])('registrar a resposta com a observação "%s"', async (note, stored) => {
		const { event, sent } = at(() => Response.json(proposal({ answer: answer() })), {
			body: { decision: 'rejected', note, ...CONFIRMED }
		});
		expect(await actions.responder(event)).toMatchObject({
			notice: { kind: 'success', text: 'Resposta registrada' }
		});
		expect(await sent()).toEqual([
			['POST', `${ROUTE}/answer`, { decision: 'rejected', note: stored }]
		]);
	});

	it('uma resposta que não existe não chega à API', async () => {
		const { event, sent } = at(noContent, { body: { decision: 'talvez', ...CONFIRMED } });
		expect(failure(await actions.responder(event)).status).toBe(400);
		expect(await sent()).toEqual([]);
	});

	it.each([
		['cria', () => Response.json({ id: DRAFT_ID }, { status: 201 })],
		['já existe', () => problem(409, 'draft-exists', { existing: { id: DRAFT_ID } })]
	])('nova versão (%s): abre o rascunho', async (_, respond) => {
		const { event, sent } = at(respond, { body: { id: BUDGET_ID } });
		const outcome = await thrown(actions['nova-versao'](event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			`/t/atelie-lume/propostas/${DRAFT_ID}`
		]);
		expect(await sent()).toEqual([['POST', `/budgets/${BUDGET_ID}/proposals`, null]]);
	});

	it('nova versão recusada diz por quê', async () => {
		const { event } = at(() => problem(409, 'proposal-limit'), { body: { id: BUDGET_ID } });
		expect(failure(await actions['nova-versao'](event)).data).toHaveProperty(
			'notice.text',
			'Este orçamento já tem 20 versões, o máximo por enquanto. Duplique-o para continuar.'
		);
	});
});
