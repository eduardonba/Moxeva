import { isHttpError } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { problem, RECORD_ID, serverEvent, thrown } from '../../../../../test/server-event.js';
import { load } from './+page.server.js';

const none = { items: [], page: 1, page_size: 25, total: 0 };
const customer = { id: RECORD_ID, name: 'Ótica Central', archived: false };

afterEach(() => vi.unstubAllGlobals());

describe('lista de orçamentos', () => {
	it.each([
		['', '/budgets?archived=false&page=1'],
		['?busca=%20Jo%C3%A3o%20&arquivados=1&pagina=3', '/budgets?q=Jo%C3%A3o&archived=true&page=3'],
		['?situacao=none&arquivados=1', '/budgets?state=none&archived=true&page=1'],
		// O que não existe na tela não chega à API.
		['?tipo=person&cliente=../x', '/budgets?archived=false&page=1']
	])('endereço %s', async (search, asked) => {
		const { event, sent } = serverEvent(`/orcamentos${search}`, () => Response.json(none));
		expect(await load(event)).toMatchObject({ budgets: none, customer: undefined });
		expect(await sent()).toEqual([['GET', asked, null]]);
	});

	it('filtrada por cliente, traz o nome dele e nenhum outro dado', async () => {
		const { event, sent } = serverEvent(`/orcamentos?cliente=${RECORD_ID}`, (request) =>
			Response.json(
				new URL(request.url).pathname.endsWith('/budgets')
					? none
					: { ...customer, document: '52998224725', email: 'otica@exemplo.com' }
			)
		);
		const data = await load(event);
		expect(data).toHaveProperty('customer', customer);
		expect(data).toHaveProperty('query.customer', RECORD_ID);
		expect(await sent()).toEqual([
			['GET', `/budgets?customer=${RECORD_ID}&archived=false&page=1`, null],
			['GET', `/customers/${RECORD_ID}`, null]
		]);
	});

	it('um cliente que não existe é página não encontrada', async () => {
		const { event } = serverEvent(`/orcamentos?cliente=${RECORD_ID}`, (request) =>
			new URL(request.url).pathname.endsWith('/budgets')
				? Response.json(none)
				: problem(404, 'not-found')
		);
		expect(isHttpError(await thrown(load(event)), 404)).toBe(true);
	});

	it('sabe quando um orçamento acabou de ser excluído', async () => {
		const { event } = serverEvent('/orcamentos?excluido=1', () => Response.json(none));
		expect(await load(event)).toMatchObject({ deleted: true });
	});

	it('sem resposta da API, não finge que a lista está vazia', async () => {
		const { event } = serverEvent('/orcamentos', () => problem(503, 'overloaded'));
		expect(isHttpError(await thrown(load(event)), 503)).toBe(true);
	});
});
