import { describe, expect, it } from 'vitest';
import { telHref } from './phone.js';

describe('telHref', () => {
	it.each([
		['(11) 98765-4321', 'tel:11987654321'],
		['+55 (11) 98765-4321', 'tel:+5511987654321'],
		['11 3333.4444', 'tel:1133334444'],
		// O ramal se digita depois que atendem.
		['(11) 3333-4444 ramal 12', 'tel:1133334444'],
		['Loja: 3333-4444', 'tel:33334444'],
		['3333-4444 / 98888-7777', 'tel:33334444']
	])('%s → %s', (phone, href) => {
		expect(telHref(phone)).toBe(href);
	});

	it('sem um número completo em sequência, não há para onde ligar', () => {
		expect(telHref('1234 e 5678')).toBeUndefined();
	});
});
