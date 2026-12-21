import { describe, expect, it } from 'vitest';
import { BRAND, pageTitle } from './brand.js';

describe('marca', () => {
	it('nome e descrição do produto', () => {
		expect(BRAND).toEqual({ name: 'Moxeva', tagline: 'Gestão comercial' });
	});
	it('título padrão da aba', () => {
		expect(pageTitle()).toBe('Moxeva — Gestão comercial');
	});
	it('título de uma página', () => {
		expect(pageTitle('Clientes')).toBe('Clientes — Moxeva');
	});
});
