import { isHttpError } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { problem, serverEvent, thrown } from '../../../../../test/server-event.js';
import { load } from './+page.server.js';

const nothing = { items: [], page: 1, page_size: 25, total: 0 };

afterEach(() => vi.unstubAllGlobals());

describe('lista do catálogo', () => {
	it.each([
		['', '/catalog?archived=false&page=1'],
		[
			'?busca=1/4&tipo=service&arquivados=1&pagina=2',
			'/catalog?q=1%2F4&kind=service&archived=true&page=2'
		],
		['?tipo=person', '/catalog?archived=false&page=1']
	])('endereço %s', async (search, asked) => {
		const { event, sent } = serverEvent(`/catalogo${search}`, () => Response.json(nothing));
		expect(await load(event)).toMatchObject({ items: nothing });
		expect(await sent()).toEqual([['GET', asked, null]]);
	});

	it('avisa o que acabou de acontecer com um item', async () => {
		const flags = async (search: string) => {
			const { event } = serverEvent(`/catalogo${search}`, () => Response.json(nothing));
			return load(event);
		};
		expect(await flags('')).toMatchObject({ done: undefined });
		expect(await flags('?cadastrado=1')).toMatchObject({ done: 'Item cadastrado' });
		expect(await flags('?excluido=1')).toMatchObject({ done: 'Item excluído' });
	});

	it('sem resposta da API, não finge que a lista está vazia', async () => {
		const { event } = serverEvent('/catalogo', () => problem(503, 'overloaded'));
		expect(isHttpError(await thrown(load(event)), 503)).toBe(true);
	});
});
