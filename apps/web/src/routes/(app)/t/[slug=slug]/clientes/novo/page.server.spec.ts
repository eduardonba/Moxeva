import { isActionFailure, isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FREE, subscriptionTo } from '#lib/features/billing/plan.fixture.js';
import { problem, RECORD_ID, serverEvent, thrown } from '../../../../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const EMPTY_BODY = {
	kind: 'person',
	name: 'Ana',
	document: null,
	email: null,
	phone: null,
	address: null,
	notes: null
};

afterEach(() => vi.unstubAllGlobals());

describe('novo cliente', () => {
	it('sem customers.write é 403', async () => {
		const { event } = serverEvent('/clientes/novo', () => Response.json({}));
		expect(isHttpError(await thrown(load(event)), 403)).toBe(true);
	});

	it('quem pode recebe o formulário vazio, que começa em Pessoa', async () => {
		const { event } = serverEvent('/clientes/novo', () => Response.json(subscriptionTo(FREE)), {
			permissions: ['customers.write']
		});
		expect(await load(event)).toMatchObject({ form: { data: { kind: 'person', name: '' } } });
	});

	it('cadastra e abre o cliente', async () => {
		const { event, sent } = serverEvent(
			'/clientes/novo',
			() => Response.json({ id: RECORD_ID }, { status: 201 }),
			{ body: { name: ' Ana ' } }
		);
		const outcome = await thrown(actions.default(event));
		expect(isRedirect(outcome) && [outcome.status, outcome.location]).toEqual([
			303,
			`/t/atelie-lume/clientes/${RECORD_ID}`
		]);
		expect(await sent()).toEqual([['POST', '/customers', EMPTY_BODY]]);
	});

	it('documento repetido: o erro fica no campo, e o aviso leva ao outro cadastro', async () => {
		const existing = { id: RECORD_ID, archived: true };
		const message = 'Outro cliente já usa este documento.';
		const errors = [{ field: 'document', code: 'duplicate', message }];
		const { event } = serverEvent(
			'/clientes/novo',
			() => problem(409, 'duplicate', { errors, existing }),
			{ body: { name: 'Ana', document: '529.982.247-25', notes: 'Prefere e-mail' } }
		);
		const result = await actions.default(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.status).toBe(409);
		expect(result.data).toMatchObject({
			form: {
				data: { name: 'Ana', notes: 'Prefere e-mail' },
				errors: { document: [message] },
				message: { kind: 'duplicate', existing }
			}
		});
	});

	it('o que está errado nem chega à API', async () => {
		const { event, send } = serverEvent('/clientes/novo', () => Response.json({}), {
			body: { name: '', document: '529.982.247-26' }
		});
		const result = await actions.default(event);
		if (!isActionFailure(result)) return expect.unreachable();
		expect(result.data).toHaveProperty('form.errors', {
			name: expect.any(Array) as string[],
			document: expect.any(Array) as string[]
		});
		expect(send).not.toHaveBeenCalled();
	});
});
