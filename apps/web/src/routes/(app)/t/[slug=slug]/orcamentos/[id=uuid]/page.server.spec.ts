import { isActionFailure, isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { CONFIRMED } from '#lib/utils/action.js';
import {
	noContent,
	problem,
	RECORD_ID,
	serverEvent,
	thrown
} from '../../../../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const PAGE = `/orcamentos/${RECORD_ID}`;
const ROUTE = `/budgets/${RECORD_ID}`;
const COPY_ID = '01a29fd5-236a-75ed-9575-d0b687496ed7';

afterEach(() => vi.unstubAllGlobals());

describe('abrir um orçamento', () => {
	it('traz o orçamento e a página pedida do histórico', async () => {
		const history = { items: [], page: 2, page_size: 25, total: 30 };
		const { event, sent } = serverEvent(`${PAGE}?pagina=2`, (request) =>
			Response.json(request.url.includes('/history') ? history : { id: RECORD_ID })
		);
		expect(await load(event)).toEqual({ budget: { id: RECORD_ID }, history });
		expect(await sent()).toEqual([
			['GET', ROUTE, null],
			['GET', `${ROUTE}/history?page=2`, null]
		]);
	});

	it('aprovado, traz de quem é a resposta', async () => {
		const answer = { decision: 'approved', by_client: false, name: 'Ana Lima' };
		const proposals = [
			{ id: COPY_ID, state: 'approved' },
			{ id: RECORD_ID, state: 'canceled' }
		];
		const { event, sent } = serverEvent(PAGE, (request) =>
			Response.json(
				request.url.includes('/proposals/')
					? { answer }
					: request.url.includes('/history')
						? { items: [] }
						: { id: RECORD_ID, locked: true, proposals }
			)
		);
		expect(await load(event)).toHaveProperty('approval', answer);
		expect(await sent()).toContainEqual(['GET', `/proposals/${COPY_ID}`, null]);
	});

	it('o que não existe, ou é de outra empresa, é página não encontrada', async () => {
		const { event } = serverEvent(PAGE, () => problem(404, 'not-found'));
		expect(isHttpError(await thrown(load(event)), 404)).toBe(true);
	});
});

describe('ações do orçamento', () => {
	it.each([
		['arquivar', `${ROUTE}/archive`, 'Orçamento arquivado'],
		['desarquivar', `${ROUTE}/restore`, 'Orçamento desarquivado']
	] as const)('%s', async (name, path, text) => {
		const { event, sent } = serverEvent(PAGE, noContent);
		expect(await actions[name](event)).toEqual({
			place: 'orcamento',
			notice: { kind: 'success', text }
		});
		expect(await sent()).toEqual([['POST', path, null]]);
	});

	it('duplicar abre o orçamento novo', async () => {
		const { event, sent } = serverEvent(PAGE, () =>
			Response.json({ id: COPY_ID }, { status: 201 })
		);
		const outcome = await thrown(actions.duplicar(event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			`/t/atelie-lume/orcamentos/${COPY_ID}`
		]);
		expect(await sent()).toEqual([['POST', `${ROUTE}/duplicate`, null]]);
	});

	it('duplicar com o cliente arquivado diz o que fazer', async () => {
		const { event } = serverEvent(PAGE, () => problem(409, 'customer-archived'));
		const result = await actions.duplicar(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({
			notice: { text: 'O cliente está arquivado. Desarquive-o antes de duplicar.' }
		});
	});

	it.each([
		['cria', () => Response.json({ id: COPY_ID }, { status: 201 })],
		['já existe', () => problem(409, 'draft-exists', { existing: { id: COPY_ID } })]
	])('proposta (%s): abre o rascunho', async (_, respond) => {
		const { event, sent } = serverEvent(PAGE, respond);
		const outcome = await thrown(actions.proposta(event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			`/t/atelie-lume/propostas/${COPY_ID}`
		]);
		expect(await sent()).toEqual([['POST', `${ROUTE}/proposals`, null]]);
	});

	// O botão enviado antes de o JavaScript carregar não passou pela janela que pergunta.
	it('excluir sem confirmar não apaga: a página pergunta', async () => {
		const { event, sent } = serverEvent(PAGE, noContent);
		expect(await actions.excluir(event)).toEqual({ place: 'orcamento', confirming: true });
		expect(await sent()).toEqual([]);
	});

	it('excluir volta para a lista, que confirma', async () => {
		const { event, sent } = serverEvent(PAGE, noContent, { body: CONFIRMED });
		const outcome = await thrown(actions.excluir(event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			'/t/atelie-lume/orcamentos?excluido=1'
		]);
		expect(await sent()).toEqual([['DELETE', ROUTE, null]]);
	});
});
