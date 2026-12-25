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

const PAGE = `/catalogo/${RECORD_ID}`;
const ROUTE = `/catalog/${RECORD_ID}`;
const item = {
	id: RECORD_ID,
	kind: 'service',
	code: null,
	name: 'Conserto',
	description: null,
	unit: 'hora',
	unit_price: '10.00',
	revision: 2,
	archived: false
};
const typed = { kind: 'service', name: 'Conserto', unit: 'hora', unit_price: '12', revision: '1' };

afterEach(() => vi.unstubAllGlobals());

describe('abrir um item', () => {
	it('quem pode mudar recebe o formulário com o que está salvo', async () => {
		const { event } = serverEvent(PAGE, () => Response.json(item), {
			permissions: ['catalog.write']
		});
		expect(await load(event)).toMatchObject({
			item,
			form: { data: { name: 'Conserto', unit_price: '10.00', revision: 2 }, errors: {} }
		});
	});

	it('quem só lê recebe o item, sem formulário', async () => {
		const { event } = serverEvent(PAGE, () => Response.json(item));
		expect(await load(event)).toEqual({ item, form: undefined });
	});

	it('o que não existe é página não encontrada', async () => {
		const { event } = serverEvent(PAGE, () => problem(404, 'not-found'));
		expect(isHttpError(await thrown(load(event)), 404)).toBe(true);
	});
});

describe('salvar', () => {
	it('fica na página, com a revisão nova para a próxima edição', async () => {
		const saved = { ...item, unit_price: '12.00' };
		const { event, sent } = serverEvent(PAGE, () => Response.json(saved), { body: typed });
		expect(await actions.salvar(event)).toMatchObject({
			form: {
				data: { unit_price: '12.00', revision: 2 },
				message: { kind: 'success', text: 'Item salvo' }
			}
		});
		const { kind, code, name, description, unit } = item;
		const data = { kind, code, name, description, unit, unit_price: '12.00' };
		expect(await sent()).toEqual([['PUT', ROUTE, { revision: 1, item: data }]]);
	});

	it('se alguém salvou antes, mostra o que mudou e mantém o que foi digitado', async () => {
		const { event } = serverEvent(
			PAGE,
			(request) => (request.method === 'PUT' ? problem(409, 'stale') : Response.json(item)),
			{ body: typed }
		);
		const result = await actions.salvar(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.status).toBe(409);
		expect(result.data).toMatchObject({
			form: {
				data: { unit_price: '12.00', revision: 2 },
				message: { kind: 'stale', changes: [{ label: 'Preço', value: 'R$\u00a010,00' }] }
			}
		});
	});
});

describe('ações do item', () => {
	it.each([
		['arquivar', `${ROUTE}/archive`, 'Item arquivado'],
		['desarquivar', `${ROUTE}/restore`, 'Item desarquivado']
	] as const)('%s', async (name, path, text) => {
		const { event, sent } = serverEvent(PAGE, noContent);
		expect(await actions[name](event)).toEqual({
			place: 'item',
			notice: { kind: 'success', text }
		});
		expect(await sent()).toEqual([['POST', path, null]]);
	});

	// O botão enviado antes de o JavaScript carregar não passou pela janela que pergunta.
	it('excluir sem confirmar não apaga: a página pergunta', async () => {
		const { event, sent } = serverEvent(PAGE, noContent);
		expect(await actions.excluir(event)).toEqual({ place: 'item', confirming: true });
		expect(await sent()).toEqual([]);
	});
	it('excluir volta para a lista, que confirma', async () => {
		const { event, sent } = serverEvent(PAGE, noContent, { body: CONFIRMED });
		const outcome = await thrown(actions.excluir(event));
		expect(isRedirect(outcome) && outcome.location).toBe('/t/atelie-lume/catalogo?excluido=1');
		expect(await sent()).toEqual([['DELETE', ROUTE, null]]);
	});
});
