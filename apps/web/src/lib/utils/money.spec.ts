import { describe, expect, it } from 'vitest';
import { formatMoneyInput, parseMoneyInput } from './money.js';

describe('parseMoneyInput', () => {
	it.each([
		['1.234,56', '1234.56'],
		['R$ 1.234,56', '1234.56'],
		['  12,5 ', '12.50'],
		['0,00', '0.00'],
		['007', '7.00'],
		['1234', '1234.00'],
		['1.234', '1234.00'],
		['999.999.999.999,99', '999999999999.99'],
		// Copiado de uma planilha, ou enviado pelo próprio site. Milhar teria 3 dígitos.
		['1234.56', '1234.56'],
		['0.05', '0.05']
	])('%j → %j', (input, expected) => {
		expect(parseMoneyInput(input)).toBe(expected);
	});

	it.each([
		['1234.5', 'ponto em grupo sem 3 dígitos'],
		['1.23.45', 'dois pontos fora de lugar'],
		['1000000000000.00', '13 dígitos inteiros com ponto'],
		['1,234', '3 casas decimais'],
		['-5', 'negativo'],
		['', 'vazio'],
		['abc', 'texto'],
		['1.000.000.000.000,00', '13 dígitos inteiros'],
		['1..234', 'pontos seguidos'],
		[',5', 'sem parte inteira'],
		['12,', 'vírgula sem decimais']
	])('%j é recusado (%s)', (input) => {
		expect(parseMoneyInput(input)).toBeNull();
	});
});

describe('formatMoneyInput', () => {
	it('formata com milhar e 2 casas', () => {
		expect(formatMoneyInput('1234.5')).toBe('1.234,50');
	});
	it('mantém a precisão de valores grandes', () => {
		expect(formatMoneyInput('999999999999.99')).toBe('999.999.999.999,99');
	});
});
