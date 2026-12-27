import { describe, expect, it } from 'vitest';
import { clearedHref, listHref, readListQuery } from './list-query.js';

const KINDS = ['person', 'company'] as const;
const read = (search: string) =>
	readListQuery(new URL(`https://app.exemplo/t/lume/clientes${search}`), KINDS);

describe('readListQuery', () => {
	it('lê a busca, o tipo, a situação e a página', () => {
		expect(read('?busca=+ana+&tipo=company&arquivados=1&pagina=3')).toEqual({
			q: 'ana',
			kind: 'company',
			archived: true,
			page: 3
		});
	});

	// Sem JavaScript, o formulário manda todos os campos, mesmo os vazios.
	it.each([
		'',
		'?busca=&tipo=&arquivados=',
		'?tipo=x&arquivados=sim&pagina=0',
		'?pagina=-1',
		'?pagina=99999999999999999999'
	])('em %j, o que falta ou não vale vira o padrão', (search) => {
		expect(read(search)).toEqual({ q: '', kind: undefined, archived: false, page: 1 });
	});

	it('uma busca longa demais é cortada no limite da API', () => {
		expect(read(`?busca=${'é'.repeat(200)}`).q).toBe('é'.repeat(120));
	});
});

describe('lista sem tipos, com filtro por cliente', () => {
	const customer = '01a29fd5-236a-75ed-9575-d0b687496ed2';
	const readBudgets = (search: string) =>
		readListQuery(new URL(`https://app.exemplo/t/lume/orcamentos${search}`));

	it('lê o cliente e ignora o tipo', () => {
		expect(readBudgets(`?cliente=${customer}&tipo=person`)).toEqual({
			q: '',
			kind: undefined,
			customer,
			archived: false,
			page: 1
		});
	});

	it('um cliente malformado é ignorado', () => {
		expect(readBudgets('?cliente=../x').customer).toBeUndefined();
	});

	it('o filtro continua ao mudar de página', () => {
		expect(listHref('/orcamentos', readBudgets(`?cliente=${customer}`), 2)).toBe(
			`/orcamentos?cliente=${customer}&pagina=2`
		);
	});
});

describe('lista com situações', () => {
	const STATES = ['sent', 'open'] as const;
	const readProposals = (search: string) =>
		readListQuery(new URL(`https://app.exemplo/t/lume/propostas${search}`), [], STATES);

	it('lê a situação, e ignora a que não existe', () => {
		expect(readProposals('?situacao=open')).toEqual({
			q: '',
			kind: undefined,
			state: 'open',
			archived: false,
			page: 1
		});
		expect(readProposals('?situacao=x').state).toBeUndefined();
		expect(read('?situacao=open')).not.toHaveProperty('state');
	});

	it('continua ao mudar de página, e some ao limpar', () => {
		const query = readProposals('?situacao=open&busca=ana');
		expect(listHref('/propostas', query, 2)).toBe('/propostas?busca=ana&situacao=open&pagina=2');
		expect(clearedHref('/propostas', query)).toBe('/propostas');
	});
});

describe('listHref', () => {
	it('leva só o que foi escolhido', () => {
		const none = { q: '', kind: undefined, archived: false };
		expect(listHref('/clientes', none, 1)).toBe('/clientes');
		expect(listHref('/clientes', none, 2)).toBe('/clientes?pagina=2');
		const all = { q: 'a & b', kind: 'person', archived: true };
		expect(listHref('/clientes', all, 2)).toBe(
			'/clientes?busca=a+%26+b&tipo=person&arquivados=1&pagina=2'
		);
	});
});
