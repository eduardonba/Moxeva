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

const CONTACT_ID = '01a29fd5-236a-75ed-9575-d0b687496ed7';
const PAGE = `/clientes/${RECORD_ID}`;
const ROUTE = `/customers/${RECORD_ID}`;
const contact = { id: CONTACT_ID, name: 'Zeca', role: 'Compras', email: null, phone: null };
const customer = { id: RECORD_ID, name: 'Ótica Central', contacts: [contact] };
const canWrite = { permissions: ['customers.write'] };
const budgets = { items: [], page: 1, page_size: 25, total: 0 };
const answer = (request: Request) =>
	Response.json(new URL(request.url).pathname.endsWith('/budgets') ? budgets : customer);

afterEach(() => vi.unstubAllGlobals());

describe('abrir um cliente', () => {
	it('quem pode mudar recebe um formulário por contato, com o identificador dele', async () => {
		const { event, sent } = serverEvent(PAGE, answer, canWrite);
		expect(await load(event)).toMatchObject({
			customer,
			budgets,
			contactForms: [
				{ id: CONTACT_ID, data: { name: 'Zeca', role: 'Compras', email: '', phone: '' } }
			],
			newContact: { data: { name: '' } }
		});
		expect(await sent()).toEqual([
			['GET', ROUTE, null],
			['GET', `/budgets?customer=${RECORD_ID}`, null]
		]);
	});

	it('excluir quem ganhou um orçamento no meio do caminho explica que só dá para arquivar', async () => {
		const { event } = serverEvent(PAGE, () => problem(409, 'in-use'), { body: CONFIRMED });
		const result = await actions.excluir(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({
			notice: { text: 'Já está em um orçamento, então só pode ser arquivado.' }
		});
	});

	it('quem só lê não recebe formulários', async () => {
		const { event } = serverEvent(PAGE, answer);
		expect(await load(event)).toMatchObject({ customer, contactForms: [] });
	});

	it('o que não existe, ou é de outra empresa, é página não encontrada', async () => {
		const { event } = serverEvent(PAGE, () => problem(404, 'not-found'), canWrite);
		expect(isHttpError(await thrown(load(event)), 404)).toBe(true);
	});
});

describe('ações do cliente', () => {
	it.each([
		['arquivar', 'POST', `${ROUTE}/archive`, 'Cliente arquivado'],
		['desarquivar', 'POST', `${ROUTE}/restore`, 'Cliente desarquivado']
	] as const)('%s', async (name, method, path, text) => {
		const { event, sent } = serverEvent(PAGE, noContent);
		expect(await actions[name](event)).toEqual({
			place: 'cliente',
			notice: { kind: 'success', text }
		});
		expect(await sent()).toEqual([[method, path, null]]);
	});

	// O botão enviado antes de o JavaScript carregar não passou pela janela que pergunta.
	it('excluir sem confirmar não apaga: a página pergunta', async () => {
		const { event, sent } = serverEvent(PAGE, noContent);
		expect(await actions.excluir(event)).toEqual({ place: 'cliente', confirming: true });
		expect(await sent()).toEqual([]);
	});
	it('excluir volta para a lista, que confirma', async () => {
		const { event, sent } = serverEvent(PAGE, noContent, { body: CONFIRMED });
		const outcome = await thrown(actions.excluir(event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			'/t/atelie-lume/clientes?excluido=1'
		]);
		expect(await sent()).toEqual([['DELETE', ROUTE, null]]);
	});

	it.each(['arquivar', 'desarquivar', 'excluir'] as const)(
		'a recusa de %s aparece na página',
		async (name) => {
			const { event } = serverEvent(PAGE, () => problem(403, 'forbidden'), {
				body: CONFIRMED
			});
			const result = await actions[name](event);
			if (!isActionFailure(result)) return expect.unreachable();
			expect(result.status).toBe(403);
			expect(result.data).toMatchObject({ place: 'cliente', notice: { kind: 'error' } });
		}
	);
});

describe('contatos', () => {
	const body = { name: ' Zeca ', role: '', email: 'zeca@x.com', phone: '' };
	const sentBody = { name: 'Zeca', role: null, email: 'zeca@x.com', phone: null };

	it('adiciona, limpa os campos e confirma', async () => {
		const { event, sent } = serverEvent(PAGE, () => Response.json(contact, { status: 201 }), {
			body
		});
		const success = { kind: 'success', text: 'Contato adicionado' };
		expect(await actions.contato(event)).toMatchObject({
			form: { data: { name: '', role: '', email: '', phone: '' }, message: success },
			place: 'contatos',
			notice: success
		});
		expect(await sent()).toEqual([['POST', `${ROUTE}/contacts`, sentBody]]);
	});

	it('edita o contato certo', async () => {
		const { event, sent } = serverEvent(PAGE, () => Response.json(contact), {
			body: { ...body, id: CONTACT_ID }
		});
		expect(await actions['editar-contato'](event)).toMatchObject({
			form: { id: CONTACT_ID, message: { kind: 'success', text: 'Contato salvo' } },
			place: 'contatos'
		});
		expect(await sent()).toEqual([['PUT', `${ROUTE}/contacts/${CONTACT_ID}`, sentBody]]);
	});

	// Sem JavaScript, é pelo identificador que a página sabe em qual contato mostrar o erro.
	it('o erro volta no formulário do mesmo contato', async () => {
		const { event, send } = serverEvent(PAGE, noContent, {
			body: { ...body, name: '', id: CONTACT_ID }
		});
		const result = await actions['editar-contato'](event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({
			form: { id: CONTACT_ID, errors: { name: ['Informe o nome.'] } }
		});
		expect(send).not.toHaveBeenCalled();
	});

	it('remove', async () => {
		const { event, sent } = serverEvent(PAGE, noContent, { body: { id: CONTACT_ID } });
		expect(await actions['remover-contato'](event)).toEqual({
			place: 'contatos',
			notice: { kind: 'success', text: 'Contato removido' }
		});
		expect(await sent()).toEqual([['DELETE', `${ROUTE}/contacts/${CONTACT_ID}`, null]]);
	});

	it.each(['editar-contato', 'remover-contato'] as const)(
		'%s sem um identificador válido não chega à API',
		async (name) => {
			const { event, send } = serverEvent(PAGE, noContent, { body: { ...body, id: '../x' } });
			const result = await actions[name](event);
			expect(isActionFailure(result) && result.status).toBe(400);
			expect(send).not.toHaveBeenCalled();
		}
	);
});
