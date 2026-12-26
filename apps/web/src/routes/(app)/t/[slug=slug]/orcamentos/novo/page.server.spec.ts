import { isActionFailure, isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { problem, RECORD_ID, serverEvent, thrown } from '../../../../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const canWrite = { permissions: ['budgets.write'] };
const customer = { id: RECORD_ID, name: 'Ótica Central', archived: false };
const PAGE = '/orcamentos/novo';
const FROM_CUSTOMER = `${PAGE}?cliente=${RECORD_ID}`;
const body = { customer_id: RECORD_ID, title: ' Reforma  da loja ' };

afterEach(() => vi.unstubAllGlobals());

describe('abrir', () => {
	it('sem budgets.write é 403', async () => {
		const { event } = serverEvent(PAGE, () => Response.json({}));
		expect(isHttpError(await thrown(load(event)), 403)).toBe(true);
	});

	it('começa sem cliente', async () => {
		const { event, send } = serverEvent(PAGE, () => Response.json({}), canWrite);
		expect(await load(event)).toMatchObject({
			form: { data: { customer_id: '', title: '' } },
			customer: undefined
		});
		expect(send).not.toHaveBeenCalled();
	});

	it('vindo de um cliente, já o traz escolhido', async () => {
		const { event, sent } = serverEvent(FROM_CUSTOMER, () => Response.json(customer), canWrite);
		expect(await load(event)).toMatchObject({
			form: { data: { customer_id: RECORD_ID } },
			customer: { id: RECORD_ID, name: 'Ótica Central' },
			unusable: undefined
		});
		expect(await sent()).toEqual([['GET', `/customers/${RECORD_ID}`, null]]);
	});

	it('um cliente arquivado não vem escolhido, e a página explica', async () => {
		const archived = { ...customer, archived: true };
		const { event } = serverEvent(FROM_CUSTOMER, () => Response.json(archived), canWrite);
		expect(await load(event)).toMatchObject({
			form: { data: { customer_id: '' } },
			customer: undefined,
			unusable: 'Ótica Central está arquivado. Escolha outro cliente ou desarquive-o antes.'
		});
	});

	it('um cliente que não existe mais não impede de começar', async () => {
		const { event } = serverEvent(FROM_CUSTOMER, () => problem(404, 'not-found'), canWrite);
		expect(await load(event)).toMatchObject({ customer: undefined });
	});
});

describe('começar o orçamento', () => {
	it('cria e abre o editor', async () => {
		const { event, sent } = serverEvent(
			PAGE,
			() => Response.json({ id: RECORD_ID }, { status: 201 }),
			{ body }
		);
		const outcome = await thrown(actions.default(event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			`/t/atelie-lume/orcamentos/${RECORD_ID}`
		]);
		expect(await sent()).toEqual([
			['POST', '/budgets', { customer_id: RECORD_ID, title: 'Reforma da loja' }]
		]);
	});

	it('o que falta nem chega à API', async () => {
		const { event, send } = serverEvent(PAGE, () => Response.json({}), { body: { title: ' ' } });
		const result = await actions.default(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toHaveProperty('form.errors', {
			customer_id: ['Escolha um cliente.'],
			title: ['Informe o título.']
		});
		expect(send).not.toHaveBeenCalled();
	});

	it('um identificador que não vale também não', async () => {
		const { event, send } = serverEvent(PAGE, () => Response.json({}), {
			body: { ...body, customer_id: 'x' }
		});
		expect(isActionFailure(await actions.default(event))).toBe(true);
		expect(send).not.toHaveBeenCalled();
	});

	it('uma falha mantém o cliente e o título para tentar de novo', async () => {
		const { event } = serverEvent(PAGE, () => problem(503, 'overloaded'), { body });
		const result = await actions.default(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({
			form: {
				data: { customer_id: RECORD_ID, title: 'Reforma da loja' },
				message: { kind: 'error' }
			}
		});
	});
});
