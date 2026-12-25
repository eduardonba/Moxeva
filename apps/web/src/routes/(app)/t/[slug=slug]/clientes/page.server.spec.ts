import { isHttpError } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { problem, serverEvent, thrown } from '../../../../../test/server-event.js';
import { load } from './+page.server.js';

const nobody = { items: [], page: 1, page_size: 25, total: 0 };

afterEach(() => vi.unstubAllGlobals());

describe('lista de clientes', () => {
	it.each([
		['', '/customers?archived=false&page=1'],
		[
			'?busca=%20Jo%C3%A3o%20&tipo=company&arquivados=1&pagina=3',
			'/customers?q=Jo%C3%A3o&kind=company&archived=true&page=3'
		],
		// O que não existe na tela não chega à API.
		['?tipo=product&pagina=0', '/customers?archived=false&page=1']
	])('endereço %s', async (search, asked) => {
		const { event, sent } = serverEvent(`/clientes${search}`, () => Response.json(nobody));
		await load(event);
		expect(await sent()).toEqual([['GET', asked, null]]);
	});

	it('devolve a lista, o que está aplicado e se um cliente acabou de ser excluído', async () => {
		const plain = serverEvent('/clientes?busca=ana', () => Response.json(nobody));
		expect(await load(plain.event)).toMatchObject({
			customers: nobody,
			query: { q: 'ana', kind: undefined, archived: false },
			deleted: false
		});
		const after = serverEvent('/clientes?excluido=1', () => Response.json(nobody));
		expect(await load(after.event)).toMatchObject({ deleted: true });
	});

	it('sem resposta da API, não finge que a lista está vazia', async () => {
		const { event } = serverEvent('/clientes', () => problem(503, 'overloaded'));
		expect(isHttpError(await thrown(load(event)), 503)).toBe(true);
	});
});
