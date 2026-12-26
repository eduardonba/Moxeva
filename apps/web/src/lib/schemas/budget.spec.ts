import { describe, expect, it } from 'vitest';
import {
	budgetSchema,
	checkBudget,
	itemErrors,
	newBudgetSchema,
	previewBody,
	toBudgetBody,
	type BudgetData,
	type BudgetItemData
} from './budget.js';

const CUSTOMER = '0192f0c1-0000-7000-8000-000000000001';

const item = (changes: Partial<BudgetItemData> = {}): BudgetItemData => ({
	catalog_item_id: null,
	name: 'Pintura',
	description: '',
	unit: 'm²',
	quantity: '1,5',
	unit_price: '33.33',
	discount_kind: 'percent',
	discount_value: '',
	...changes
});

const budget = (changes: Partial<BudgetData> = {}): BudgetData => ({
	customer_id: CUSTOMER,
	title: 'Reforma',
	notes: '',
	valid_until: '',
	discount_kind: 'percent',
	discount_value: '',
	items: [item()],
	...changes
});

describe('toBudgetBody', () => {
	it('leva os decimais no formato da API, e vazio como null', () => {
		expect(toBudgetBody(budgetSchema.parse(budget()))).toEqual({
			customer_id: CUSTOMER,
			title: 'Reforma',
			notes: null,
			valid_until: null,
			discount: null,
			items: [
				{
					catalog_item_id: null,
					name: 'Pintura',
					description: null,
					unit: 'm²',
					quantity: '1.5',
					unit_price: '33.33',
					discount: null
				}
			]
		});
	});

	it('desconto em percentual ou em reais', () => {
		const body = toBudgetBody(
			budgetSchema.parse(
				budget({
					discount_kind: 'amount',
					discount_value: '1.050,00',
					items: [item({ discount_value: '7,5%' }), item({ discount_value: '0' })]
				})
			)
		);
		expect(body.discount).toEqual({ kind: 'amount', value: '1050.00' });
		expect(body.items.map(({ discount }) => discount)).toEqual([
			{ kind: 'percent', value: '7.50' },
			null
		]);
	});
});

describe('checkBudget', () => {
	it('aponta o campo e a linha de cada erro', () => {
		const result = checkBudget(
			budget({
				title: ' ',
				valid_until: '2027-02-31',
				items: [item(), item({ name: '', quantity: '1.5', unit_price: '', discount_value: '101' })]
			})
		);
		expect(result.data).toBeUndefined();
		expect(result.errors).toEqual({
			title: 'Informe o título.',
			valid_until: 'Informe uma data que exista.',
			'items.1.name': 'Informe o nome.',
			'items.1.quantity': 'Use vírgula: 1,5.',
			'items.1.unit_price': 'Informe o preço.',
			'items.1.discount': 'Use um percentual de 0 a 100, com até 2 casas.'
		});
	});

	it('sem erros, devolve os dados', () => {
		const result = checkBudget(budget());
		expect(result.errors).toEqual({});
		expect(result.data?.title).toBe('Reforma');
	});

	it('mais de 200 itens não passam', () => {
		const { errors } = checkBudget(budget({ items: Array.from({ length: 201 }, () => item()) }));
		expect(errors).toEqual({ items: 'Use no máximo 200 itens.' });
	});
});

describe('previewBody', () => {
	it('só leva os números: um item sem nome não impede a conta', () => {
		expect(previewBody(budget({ title: '', items: [item({ name: '' })] }))).toEqual({
			body: {
				discount: null,
				items: [{ quantity: '1.5', unit_price: '33.33', discount: null }]
			}
		});
	});

	it('diz qual é o primeiro item com um número pela metade', () => {
		const items = [item(), item({ quantity: '1,' }), item({ unit_price: '' })];
		expect(previewBody(budget({ items }))).toEqual({ incomplete: 1 });
		expect(previewBody(budget({ discount_value: '7,' }))).toEqual({ incomplete: 'discount' });
	});
});

describe('newBudgetSchema', () => {
	it('pede o cliente e o título', () => {
		const result = newBudgetSchema.safeParse({ customer_id: '', title: '' });
		expect(result.error?.issues.map(({ path, message }) => [path[0], message])).toEqual([
			['customer_id', 'Escolha um cliente.'],
			['title', 'Informe o título.']
		]);
	});
});

describe('itemErrors', () => {
	it('separa por linha, em ordem numérica, e deixa o resto no topo', () => {
		const { top, rows } = itemErrors({
			'items.10.name': 'dez',
			'items.2.name': 'dois',
			'items.2.discount': 'desconto',
			'items.3': 'o item todo',
			total: 'grande demais',
			title: 'título'
		});
		expect(top).toEqual({ total: 'grande demais', title: 'título' });
		expect([...rows]).toEqual([
			[2, { name: 'dois', discount: 'desconto' }],
			[3, { '': 'o item todo' }],
			[10, { name: 'dez' }]
		]);
	});
});
