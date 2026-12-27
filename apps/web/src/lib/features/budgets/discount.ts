/** Separado de `budget.ts`, que traz a validação: a página do cliente só precisa disto. */
import type { components } from '#lib/api/schema.js';
import { formatQuantity } from '#lib/utils/decimal.js';
import { formatCurrency } from '#lib/utils/format.js';

type Discount = components['schemas']['Discount'];

/** "7,5%" ou "R$ 50,00". Sem desconto, vazio. */
export function formatDiscount(discount: Discount | null): string {
	if (!discount) return '';
	return discount.kind === 'percent'
		? `${formatQuantity(discount.value)}%`
		: formatCurrency(discount.value);
}
