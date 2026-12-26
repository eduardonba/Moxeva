/** Regras do orçamento que não dependem da tela. */
import type { components } from '#lib/api/schema.js';
import {
	checkBudget,
	toBudgetBody,
	type BudgetData,
	type BudgetItemData
} from '#lib/schemas/budget.js';
import type { DescribedField } from '#lib/utils/api-form.js';
import { formatQuantity } from '#lib/utils/decimal.js';
import { formatCurrency, formatDate, formatDay } from '#lib/utils/format.js';
import { formatMoneyInput } from '#lib/utils/money.js';

type Schemas = components['schemas'];

export type BudgetSummary = Schemas['BudgetSummary'];
export type BudgetDetails = Schemas['BudgetDetails'];
export type HistoryEvent = Schemas['HistoryEvent'];
type Discount = NonNullable<BudgetDetails['discount']>;

const discountFields = (discount: Discount | null) => ({
	discount_kind: discount?.kind ?? ('percent' as const),
	discount_value: !discount
		? ''
		: discount.kind === 'percent'
			? formatQuantity(discount.value)
			: formatMoneyInput(discount.value)
});

/** Item da API como nos campos da tela. */
export const toItemForm = (item: BudgetDetails['items'][number]): BudgetItemData => ({
	catalog_item_id: item.catalog_item_id,
	name: item.name,
	description: item.description ?? '',
	unit: item.unit,
	quantity: formatQuantity(item.quantity),
	unit_price: item.unit_price,
	...discountFields(item.discount)
});

/** Orçamento da API como nos campos da tela. */
export const toBudgetForm = (budget: BudgetDetails): BudgetData => ({
	customer_id: budget.customer.id,
	title: budget.title,
	notes: budget.notes ?? '',
	valid_until: budget.valid_until ?? '',
	...discountFields(budget.discount),
	items: budget.items.map(toItemForm)
});

/** O que a API guardaria, ou undefined se ela recusaria. */
function normalized(typed: BudgetData): string | undefined {
	const { data } = checkBudget(typed);
	return data && JSON.stringify(toBudgetBody(data));
}

/** Se salvar um ou o outro dá no mesmo. */
export function sameBudget(typed: BudgetData, saved: BudgetData): boolean {
	const body = normalized(typed);
	return body !== undefined && body === normalized(saved);
}

/** "7,5%" ou "R$ 50,00". Sem desconto, vazio. */
export function formatDiscount(discount: Discount | null): string {
	if (!discount) return '';
	return discount.kind === 'percent'
		? `${formatQuantity(discount.value)}%`
		: formatCurrency(discount.value);
}

/** O que está salvo de diferente do que está na tela, como a pessoa lê. */
export function describeChanges(saved: BudgetDetails, typed: BudgetData): DescribedField[] {
	const form = toBudgetForm(saved);
	const count = saved.items.length;
	const discount = ({ discount_kind, discount_value }: BudgetData) =>
		discount_value.trim() && `${discount_kind} ${discount_value}`;
	const changed: [boolean, string, string][] = [
		[form.customer_id !== typed.customer_id, 'Cliente', saved.customer.name],
		[form.title !== typed.title, 'Título', form.title],
		[form.valid_until !== typed.valid_until, 'Validade', formatDay(form.valid_until)],
		[form.notes !== typed.notes, 'Observações', form.notes],
		[discount(form) !== discount(typed), 'Desconto', formatDiscount(saved.discount)],
		[
			JSON.stringify(form.items) !== JSON.stringify(typed.items),
			'Itens',
			`${count} ${count === 1 ? 'item' : 'itens'}, ${formatCurrency(saved.subtotal)}`
		]
	];
	return changed.filter(([differs]) => differs).map(([, label, value]) => ({ label, value }));
}

const FIELD_LABEL: Record<string, string> = {
	customer: 'cliente',
	title: 'título',
	notes: 'observações',
	valid_until: 'validade',
	discount: 'desconto',
	items: 'itens'
};
const list = new Intl.ListFormat('pt-BR');

/** Uma linha do histórico. */
export function describeEvent({ action, by, fields, total, copied_from }: HistoryEvent): string {
	const who = by ?? 'Alguém que saiu';
	if (action === 'created') {
		return copied_from
			? `${who} criou o orçamento a partir do nº ${copied_from}.`
			: `${who} criou o orçamento.`;
	}
	if (action === 'archived') return `${who} arquivou.`;
	if (action === 'restored') return `${who} desarquivou.`;
	const changed = `${who} mudou ${list.format(fields.map((field) => FIELD_LABEL[field] ?? field))}.`;
	return total
		? `${changed} Total de ${formatCurrency(total.from)} para ${formatCurrency(total.to)}.`
		: changed;
}

/** Se o dia já acabou em São Paulo. A validade inclui o próprio dia. */
export function isPast(day: string, now: number): boolean {
	if (!day) return false;
	const today = formatDate(new Date(now).toISOString()).split('/').reverse().join('-');
	return day < today;
}
