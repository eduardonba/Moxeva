import { describe, expect, it } from 'vitest';
import { describeChanges, describeEvent, isPast, sameBudget, toBudgetForm } from './budget.js';
import { budget, item } from './budget.fixture.js';

describe('toBudgetForm', () => {
	it('traz os campos como a pessoa os digita', () => {
		const form = toBudgetForm(
			budget({
				valid_until: '2027-01-31',
				discount: { kind: 'percent', value: '7.50' },
				items: [
					item({ quantity: '1.5', discount: { kind: 'amount', value: '1234.50' } }),
					item({ description: null })
				]
			})
		);
		expect(form).toMatchObject({
			valid_until: '2027-01-31',
			notes: '',
			discount_kind: 'percent',
			discount_value: '7,5'
		});
		expect(form.items[0]).toMatchObject({
			quantity: '1,5',
			unit_price: '45.00',
			discount_kind: 'amount',
			discount_value: '1.234,50'
		});
		expect(form.items[1]).toMatchObject({ description: '', discount_value: '' });
	});
});

describe('sameBudget', () => {
	const saved = toBudgetForm(budget());

	it('ignora só o que a API também ignora', () => {
		expect(sameBudget({ ...saved, title: ' Reforma  da loja ' }, saved)).toBe(true);
		expect(sameBudget({ ...saved, title: 'Reforma' }, saved)).toBe(false);
	});

	it('um texto que não vale nunca é igual', () => {
		const items = [{ ...saved.items[0], quantity: '1.5' }];
		expect(sameBudget({ ...saved, items }, saved)).toBe(false);
	});
});

describe('describeChanges', () => {
	const saved = budget({ items: [item(), item({ name: 'Tinta' })], subtotal: '90.00' });
	const same = toBudgetForm(saved);

	it('igual, não diz nada', () => {
		expect(describeChanges(saved, same)).toEqual([]);
	});

	it('mostra o que está salvo em cada campo diferente', () => {
		const typed = {
			...same,
			customer_id: 'outro',
			title: 'Outro',
			notes: 'Oi',
			valid_until: '2027-01-31',
			discount_value: '10'
		};
		expect(describeChanges(saved, typed)).toEqual([
			{ label: 'Cliente', value: 'Ótica Central' },
			{ label: 'Título', value: 'Reforma da loja' },
			{ label: 'Validade', value: '' },
			{ label: 'Observações', value: '' },
			{ label: 'Desconto', value: '' }
		]);
	});

	// Trocar a ordem não muda a contagem nem o valor, e ainda assim é diferente.
	it('percebe itens trocados de lugar', () => {
		const typed = { ...same, items: same.items.toReversed() };
		expect(describeChanges(saved, typed)).toEqual([
			{ label: 'Itens', value: expect.stringMatching(/^2 itens, R\$\s90,00$/) as string }
		]);
	});
});

describe('describeEvent', () => {
	const event = {
		action: 'updated' as const,
		by: 'Ana',
		at: '2026-12-26T01:30:00Z',
		fields: [] as string[],
		total: null,
		copied_from: null
	};
	const text = (changes: object) => describeEvent({ ...event, ...changes }).replace(/\u00a0/g, ' ');

	it.each([
		[{ action: 'created' }, 'Ana criou o orçamento.'],
		[{ action: 'created', copied_from: 7 }, 'Ana criou o orçamento a partir do nº 7.'],
		[{ action: 'archived' }, 'Ana arquivou.'],
		[{ action: 'restored' }, 'Ana desarquivou.'],
		[{ fields: ['title'] }, 'Ana mudou título.'],
		[
			{ fields: ['items', 'discount'], total: { from: '45.00', to: '74.03' } },
			'Ana mudou itens e desconto. Total de R$ 45,00 para R$ 74,03.'
		],
		[
			{ fields: ['customer', 'notes', 'valid_until'] },
			'Ana mudou cliente, observações e validade.'
		],
		[{ by: null, fields: ['title'] }, 'Alguém que saiu mudou título.']
	])('%j', (changes, expected) => {
		expect(text(changes)).toBe(expected);
	});
});

describe('isPast', () => {
	// Já é dia 26 em Londres, e ainda 25 em São Paulo.
	const now = Date.parse('2026-12-26T01:30:00Z');

	it.each([
		['2026-12-24', true],
		['2026-12-25', false],
		['', false]
	])('%s', (day, expected) => {
		expect(isPast(day, now)).toBe(expected);
	});
});
