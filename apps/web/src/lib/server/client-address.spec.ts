import { describe, expect, it } from 'vitest';
import { checkAddressHeader } from './client-address.js';

describe('checkAddressHeader', () => {
	it('recusa iniciar em https sem saber de qual header vem o endereço', () => {
		for (const header of [undefined, '', ' ']) {
			const env = { ORIGIN: 'https://app.exemplo', ADDRESS_HEADER: header };
			expect(() => checkAddressHeader(env)).toThrow('ADDRESS_HEADER');
		}
	});

	it('aceita https com o header definido e http sem proxy', () => {
		for (const env of [
			{ ORIGIN: 'https://app.exemplo', ADDRESS_HEADER: 'x-forwarded-for' },
			{ ORIGIN: 'http://localhost:3000' },
			{}
		]) {
			expect(() => checkAddressHeader(env)).not.toThrow();
		}
	});
});
