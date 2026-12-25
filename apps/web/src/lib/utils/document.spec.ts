import { describe, expect, it } from 'vitest';
import { formatDocument, formatPostalCode } from './document.js';

describe('formatDocument', () => {
	it('põe a pontuação de cada tipo', () => {
		expect(formatDocument('52998224725')).toBe('529.982.247-25');
		expect(formatDocument('12ABC34501DE35')).toBe('12.ABC.345/01DE-35');
	});
	it('deixa como está o que não reconhece', () => {
		expect(formatDocument('529982')).toBe('529982');
	});
});

describe('formatPostalCode', () => {
	it('põe o hífen', () => {
		expect(formatPostalCode('01310100')).toBe('01310-100');
		expect(formatPostalCode('0131')).toBe('0131');
	});
});
