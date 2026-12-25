import { isActionFailure, isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { problem, RECORD_ID, serverEvent, thrown } from '../../../../../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const PAGE = `/clientes/${RECORD_ID}/editar`;
const customer = {
	id: RECORD_ID,
	kind: 'person',
	name: 'Ana',
	document: null,
	email: null,
	phone: '3333-4444',
	address: null,
	notes: null,
	revision: 2,
	archived: false,
	contacts: []
};
const typed = { kind: 'person', name: 'Ana Lima', phone: '3333-4444', revision: '1' };

afterEach(() => vi.unstubAllGlobals());

describe('editar cliente', () => {
	it('sem customers.write é 403', async () => {
		const { event } = serverEvent(PAGE, () => Response.json(customer));
		expect(isHttpError(await thrown(load(event)), 403)).toBe(true);
	});

	it('começa com o que está salvo', async () => {
		const { event } = serverEvent(PAGE, () => Response.json(customer), {
			permissions: ['customers.write']
		});
		expect(await load(event)).toMatchObject({
			customer: { id: RECORD_ID, name: 'Ana' },
			form: { data: { name: 'Ana', phone: '3333-4444', email: '', revision: 2 }, errors: {} }
		});
	});

	it('salva com a revisão em que a edição se baseou e volta ao cliente', async () => {
		const { event, sent } = serverEvent(PAGE, () => Response.json(customer), { body: typed });
		const outcome = await thrown(actions.default(event));
		expect(isRedirect(outcome) && outcome.location).toBe(`/t/atelie-lume/clientes/${RECORD_ID}`);
		const { kind, document, email, phone, address, notes } = customer;
		const data = { kind, name: 'Ana Lima', document, email, phone, address, notes };
		expect(await sent()).toEqual([
			['PUT', `/customers/${RECORD_ID}`, { revision: 1, customer: data }]
		]);
	});

	it('se alguém salvou antes, mostra o que mudou e mantém o que foi digitado', async () => {
		const saved = { ...customer, email: 'ana@x.com' };
		const { event, sent } = serverEvent(
			PAGE,
			(request) => (request.method === 'PUT' ? problem(409, 'stale') : Response.json(saved)),
			{ body: typed }
		);
		const result = await actions.default(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.status).toBe(409);
		expect(result.data).toMatchObject({
			form: {
				// A revisão nova: salvar de novo substitui.
				data: { name: 'Ana Lima', email: '', revision: 2 },
				message: {
					kind: 'stale',
					changes: [
						{ label: 'Nome', value: 'Ana' },
						{ label: 'E-mail', value: 'ana@x.com' }
					]
				}
			}
		});
		expect((await sent()).map(([method]) => method)).toEqual(['PUT', 'GET']);
	});

	it('se alguém excluiu o cliente, diz que ele não existe mais', async () => {
		const { event } = serverEvent(PAGE, () => problem(404, 'not-found'), { body: typed });
		const result = await actions.default(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.status).toBe(404);
		expect(result.data).toMatchObject({
			form: {
				data: { name: 'Ana Lima' },
				message: { kind: 'error' }
			}
		});
	});

	// Excluído entre a recusa e a leitura do que está salvo.
	it('se o cliente some no meio, também', async () => {
		const { event } = serverEvent(
			PAGE,
			(request) => (request.method === 'PUT' ? problem(409, 'stale') : problem(404, 'not-found')),
			{ body: typed }
		);
		const result = await actions.default(event);
		expect(isActionFailure(result) && result.status).toBe(404);
	});
});
