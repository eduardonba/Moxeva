import { isHttpError } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { problem, serverEvent, thrown } from '../../../../../test/server-event.js';
import { load } from './+page.server.js';

const none = { items: [], page: 1, page_size: 25, total: 0 };

afterEach(() => vi.unstubAllGlobals());

describe('lista de propostas', () => {
	it.each([
		['', '/proposals?page=1'],
		['?busca=%20Jo%C3%A3o%20&situacao=open&pagina=3', '/proposals?q=Jo%C3%A3o&state=open&page=3'],
		// O que não existe na tela não chega à API.
		['?situacao=none&arquivados=1&tipo=person', '/proposals?page=1']
	])('endereço %s', async (search, asked) => {
		const { event, sent } = serverEvent(`/propostas${search}`, () => Response.json(none));
		expect(await load(event)).toMatchObject({ proposals: none });
		expect(await sent()).toEqual([['GET', asked, null]]);
	});

	it('sabe quando um rascunho acabou de ser excluído', async () => {
		const { event } = serverEvent('/propostas?excluido=1', () => Response.json(none));
		expect(await load(event)).toMatchObject({ deleted: true });
	});

	it('sem resposta da API, não finge que a lista está vazia', async () => {
		const { event } = serverEvent('/propostas', () => problem(503, 'overloaded'));
		expect(isHttpError(await thrown(load(event)), 503)).toBe(true);
	});
});
