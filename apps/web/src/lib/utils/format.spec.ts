import { describe, expect, it } from 'vitest';
import { formatCurrency, formatDate, formatDateTime, formatDay } from './format';

// O Intl usa espaço não separável (U+00A0) entre o símbolo e o valor.
const nbsp = '\u00a0';

describe('datas', () => {
	it('um instante aparece no dia e na hora de São Paulo, qualquer que seja o computador', () => {
		expect(formatDate('2026-12-26T01:30:00Z')).toBe('25/12/2026');
		expect(formatDateTime('2026-12-26T01:30:00Z')).toBe('25/12/2026, 22:30');
	});

	it('um dia sem horário não muda com o fuso', () => {
		expect(formatDay('2027-01-31')).toBe('31/01/2027');
	});
});

describe('formatCurrency', () => {
	it('formata reais no padrão pt-BR', () => {
		expect(formatCurrency('1234.5')).toBe(`R$${nbsp}1.234,50`);
	});

	it('preserva a precisão de valores grandes sem converter para float', () => {
		expect(formatCurrency('9007199254740993.99')).toBe(`R$${nbsp}9.007.199.254.740.993,99`);
	});

	it('formata valores negativos', () => {
		expect(formatCurrency('-10.00')).toBe(`-R$${nbsp}10,00`);
	});

	it('rejeita entradas que não são decimais', () => {
		expect(() => formatCurrency('1,50')).toThrow(RangeError);
		expect(() => formatCurrency('abc')).toThrow(RangeError);
		expect(() => formatCurrency('')).toThrow(RangeError);
	});
});
