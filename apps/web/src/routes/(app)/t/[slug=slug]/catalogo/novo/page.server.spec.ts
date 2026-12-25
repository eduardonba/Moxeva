import { isActionFailure, isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { problem, serverEvent, thrown } from '../../../../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const body = { kind: 'service', name: ' Conserto ', unit: 'hora', unit_price: '1.234,56' };

afterEach(() => vi.unstubAllGlobals());

describe('novo item', () => {
	it('sem catalog.write é 403', async () => {
		const { event } = serverEvent('/catalogo/novo', () => Response.json({}), {
			permissions: ['customers.write']
		});
		expect(isHttpError(await thrown(load(event)), 403)).toBe(true);
	});

	it('a unidade começa em "un", e o preço, vazio', async () => {
		const { event } = serverEvent('/catalogo/novo', () => Response.json({}), {
			permissions: ['catalog.write']
		});
		expect(await load(event)).toMatchObject({
			form: { data: { kind: 'product', unit: 'un', unit_price: '' }, errors: {} }
		});
	});

	// Sem JavaScript, o preço chega como a pessoa digitou.
	it('cadastra com o preço exato e volta para a lista, que confirma', async () => {
		const { event, sent } = serverEvent(
			'/catalogo/novo',
			() => Response.json({}, { status: 201 }),
			{ body }
		);
		const outcome = await thrown(actions.default(event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			'/t/atelie-lume/catalogo?cadastrado=1'
		]);
		const item = {
			kind: 'service',
			code: null,
			name: 'Conserto',
			description: null,
			unit: 'hora',
			unit_price: '1234.56'
		};
		expect(await sent()).toEqual([['POST', '/catalog', item]]);
	});

	it('preço inválido não apaga o resto', async () => {
		const { event, send } = serverEvent('/catalogo/novo', () => Response.json({}), {
			body: { ...body, unit_price: 'dez' }
		});
		const result = await actions.default(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({
			form: {
				data: { name: ' Conserto ', unit: 'hora', unit_price: 'dez' },
				errors: { unit_price: ['Digite um valor como 1.234,56.'] }
			}
		});
		expect(send).not.toHaveBeenCalled();
	});

	it('o limite de itens aparece no formulário', async () => {
		const { event } = serverEvent('/catalogo/novo', () => problem(409, 'catalog-limit'), { body });
		const result = await actions.default(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toMatchObject({
			form: {
				message: { kind: 'error', text: expect.stringContaining('5.000 itens') as string }
			}
		});
	});
});
