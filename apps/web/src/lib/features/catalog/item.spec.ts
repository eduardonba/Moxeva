import { describe, expect, it } from 'vitest';
import { describeItem, toCatalogForm, type CatalogItem } from './item.js';

const item: CatalogItem = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	kind: 'service',
	code: null,
	name: 'Conserto',
	description: null,
	unit: 'hora',
	unit_price: '1234.50',
	revision: 3,
	archived: false,
	in_use: false,
	created_at: '2026-12-24T12:00:00Z',
	updated_at: '2026-12-24T12:00:00Z'
};

describe('item do catálogo', () => {
	it('vazio onde não há nada, e o preço como a API o escreve', () => {
		expect(toCatalogForm(item)).toEqual({
			kind: 'service',
			code: '',
			name: 'Conserto',
			description: '',
			unit: 'hora',
			unit_price: '1234.50',
			revision: 3
		});
	});

	it('descreve cada campo como a pessoa o lê', () => {
		expect(describeItem(toCatalogForm(item))).toEqual([
			{ label: 'Tipo', value: 'Serviço' },
			{ label: 'Nome', value: 'Conserto' },
			{ label: 'Código', value: '' },
			{ label: 'Unidade', value: 'hora' },
			{ label: 'Preço', value: 'R$\u00a01.234,50' },
			{ label: 'Descrição', value: '' }
		]);
	});
});
