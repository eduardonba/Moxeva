import { describe, expect, it } from 'vitest';
import { formatQuantity, parsePercent, parseQuantity, quantityError } from './decimal.js';

describe('parseQuantity', () => {
	it.each([
		['1,5', '1.5'],
		['1.500', '1500'],
		['1.234,567', '1234.567'],
		['0,001', '0.001'],
		['2,50', '2.5'],
		['007', '7'],
		['100', '100'],
		['0,10', '0.1'],
		['999999999,999', '999999999.999'],
		[' 3 ', '3']
	])('%s vale %s', (text, decimal) => {
		expect(parseQuantity(text)).toBe(decimal);
	});

	it.each(['1.5', '1,2345', '0', '0,000', '-1', '1e3', '', '1.50', '1,', ',5', '1000000000', 'x'])(
		'recusa %j',
		(text) => {
			expect(parseQuantity(text)).toBeNull();
		}
	);
});

describe('quantityError', () => {
	it.each([
		['1.5', 'Use vírgula: 1,5.'],
		['12.25', 'Use vírgula: 12,25.'],
		['', 'Informe a quantidade.'],
		['0', 'Use uma quantidade maior que zero.'],
		['1,2345', 'Use no máximo 3 casas depois da vírgula.'],
		['dois', 'Digite uma quantidade como 1,5.']
	])('%j diz como corrigir', (text, message) => {
		expect(quantityError(text)).toBe(message);
	});

	it('não reclama do que vale', () => {
		expect(quantityError('1.500')).toBeUndefined();
	});
});

describe('formatQuantity', () => {
	it.each([
		['1.5', '1,5'],
		['1500', '1.500'],
		['100', '100'],
		['0.001', '0,001'],
		['999999999.999', '999.999.999,999']
	])('%s aparece como %s, e volta igual', (decimal, text) => {
		expect(formatQuantity(decimal)).toBe(text);
		expect(parseQuantity(text)).toBe(decimal);
	});
});

describe('parsePercent', () => {
	it.each([
		['7,5', '7.50'],
		['7,5%', '7.50'],
		['7,5 %', '7.50'],
		['100', '100.00'],
		['0', '0.00'],
		['7.50', '7.50']
	])('%s vale %s', (text, decimal) => {
		expect(parsePercent(text)).toBe(decimal);
	});

	it.each(['100,01', '12,345', '-1', '1.000', '%', '', 'R$ 5'])('recusa %j', (text) => {
		expect(parsePercent(text)).toBeNull();
	});
});
