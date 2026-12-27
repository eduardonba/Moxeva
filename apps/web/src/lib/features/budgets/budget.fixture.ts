/** Orçamento de exemplo dos testes. */
import type { BudgetDetails } from './budget.js';

export const BUDGET_ID = '01a29fd5-236a-75ed-9575-d0b687496ed5';
export const CUSTOMER_ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';
export const CATALOG_ID = '01a29fd5-236a-75ed-9575-d0b687496ed3';

type Item = BudgetDetails['items'][number];

export const item = (changes: Partial<Item> = {}): Item => ({
	catalog_item_id: null,
	name: 'Lente',
	description: null,
	unit: 'un',
	quantity: '1',
	unit_price: '45.00',
	discount: null,
	total: '45.00',
	...changes
});

export const budget = (changes: Partial<BudgetDetails> = {}): BudgetDetails => ({
	id: BUDGET_ID,
	number: 12,
	title: 'Reforma da loja',
	customer: { id: CUSTOMER_ID, name: 'Ótica Central', archived: false },
	notes: null,
	valid_until: null,
	discount: null,
	items: [item()],
	subtotal: '45.00',
	discount_total: '0.00',
	total: '45.00',
	revision: 3,
	state: 'none',
	locked: false,
	customer_locked: false,
	proposals: [],
	archived: false,
	created_at: '2026-12-24T12:00:00Z',
	updated_at: '2026-12-24T12:00:00Z',
	...changes
});
