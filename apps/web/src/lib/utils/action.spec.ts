import { describe, expect, it } from 'vitest';
import { keepQuery } from './action.js';

const url = (search: string) => new URL(`https://app.exemplo/t/lume/membros${search}`);

describe('keepQuery', () => {
	it.each([
		['', '?/remover'],
		['?pagina=3', '?/remover&pagina=3'],
		['?busca=caf%C3%A9+%26+bar&pagina=3', '?/remover&busca=caf%C3%A9+%26+bar&pagina=3']
	])('com %j na página', (search, expected) => {
		expect(keepQuery('?/remover', url(search))).toBe(expected);
	});

	// Sem JavaScript, a página que responde a uma action tem o nome dela no endereço.
	it('troca a action anterior, em vez de juntar as duas', () => {
		expect(keepQuery('?/remover', url('?/funcao&pagina=3'))).toBe('?/remover&pagina=3');
		expect(keepQuery('?/remover', url('?/funcao'))).toBe('?/remover');
	});
});
