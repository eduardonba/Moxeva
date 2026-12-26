/**
 * Orçamento como nos campos da tela: tudo é o texto que a pessoa digitou, e vira o decimal da API
 * só ao sair daqui. Um texto que não vale continua na tela e nunca é trocado por outro número.
 */
import type { components } from '#lib/api/schema.js';
import { parsePercent, parseQuantity, quantityError } from '#lib/utils/decimal.js';
import { parseMoneyInput } from '#lib/utils/money.js';
import { isUuid } from '#lib/utils/uuid.js';
import { longText, requiredText } from './record-fields.js';
import { z } from './zod.js';

type Schemas = components['schemas'];

export const MAX_ITEMS = 200;
export const DISCOUNT_KINDS = [
	'percent',
	'amount'
] as const satisfies readonly Schemas['DiscountKind'][];

type DiscountText = { discount_kind: Schemas['DiscountKind']; discount_value: string };

/** Percentual ou valor → decimal da API. Vazio é nenhum desconto, e um texto que não vale é null. */
function readDiscount({ discount_kind: kind, discount_value: text }: DiscountText) {
	if (!text.trim()) return { discount: null };
	const value = kind === 'percent' ? parsePercent(text) : parseMoneyInput(text);
	if (value === null) return null;
	return { discount: value === '0.00' ? null : { kind, value } };
}

/** O que está errado no desconto. A API confere se ele cabe no valor. */
export function discountError(typed: DiscountText): string | undefined {
	if (readDiscount(typed)) return undefined;
	return typed.discount_kind === 'percent'
		? 'Use um percentual de 0 a 100, com até 2 casas.'
		: 'Digite um valor como 1.234,56.';
}

export function priceError(text: string): string | undefined {
	if (!text.trim()) return 'Informe o preço.';
	return parseMoneyInput(text) === null ? 'Digite um valor como 1.234,56.' : undefined;
}

/** O 31 de fevereiro volta como 3 de março, e por isso é recusado. */
function realDate(text: string): boolean {
	const date = new Date(`${text}T00:00:00Z`);
	return !Number.isNaN(date.getTime()) && date.toISOString().startsWith(text);
}

/** Regra que já sabe dizer o próprio erro. */
const explained = <T>(explain: (value: T) => string | undefined, path: string[] = []) =>
	z.superRefine<T>((value, context) => {
		const message = explain(value);
		if (message) context.addIssue({ code: 'custom', message, path });
	});

const title = requiredText(120, 'Informe o título.');
const discountFields = {
	discount_kind: z.enum(DISCOUNT_KINDS),
	discount_value: z.string()
};

const itemSchema = z
	.object({
		catalog_item_id: z.nullable(z.string()),
		name: requiredText(120, 'Informe o nome.'),
		description: longText(500),
		unit: requiredText(12, 'Informe a unidade.'),
		quantity: z.string().check(explained(quantityError)),
		unit_price: z.string().check(explained(priceError)),
		...discountFields
	})
	.check(explained(discountError, ['discount']));

export const budgetSchema = z
	.object({
		customer_id: z.string(),
		title,
		notes: longText(2000),
		valid_until: z
			.string()
			.check(z.refine((text) => !text || realDate(text), 'Informe uma data que exista.')),
		items: z.array(itemSchema).check(z.maxLength(MAX_ITEMS, 'Use no máximo 200 itens.')),
		...discountFields
	})
	.check(explained(discountError, ['discount']));

export type BudgetData = z.output<typeof budgetSchema>;
export type BudgetItemData = BudgetData['items'][number];

/** Cliente e título, para começar. Os itens entram no editor. */
export const newBudgetSchema = z.object({
	customer_id: z.string().check(z.refine(isUuid, 'Escolha um cliente.')),
	title
});

export type NewBudgetData = z.output<typeof newBudgetSchema>;

/** Confere tudo antes de enviar. Os erros vêm com os nomes que a API usa, como `items.1.name`. */
export function checkBudget(typed: BudgetData): {
	data?: BudgetData;
	errors: Record<string, string>;
} {
	const result = budgetSchema.safeParse(typed);
	if (result.success) return { data: result.data, errors: {} };
	const errors: Record<string, string> = {};
	// Fica o primeiro erro de cada campo.
	for (const { path, message } of result.error.issues) errors[path.join('.')] ??= message;
	return { errors };
}

const UNCHECKED = 'orçamento que não foi conferido';

function decimals(item: Omit<BudgetItemData, 'name' | 'description' | 'unit' | 'catalog_item_id'>) {
	const quantity = parseQuantity(item.quantity);
	const unit_price = parseMoneyInput(item.unit_price);
	const discount = readDiscount(item);
	if (quantity === null || unit_price === null || !discount) return null;
	return { quantity, unit_price, ...discount };
}

/** Só depois de [`checkBudget`]: um número que não vale aqui é defeito. */
export function toBudgetBody(data: BudgetData): Schemas['BudgetInput'] {
	const discount = readDiscount(data);
	if (!discount) throw new RangeError(UNCHECKED);
	return {
		customer_id: data.customer_id,
		title: data.title,
		notes: data.notes || null,
		valid_until: data.valid_until || null,
		...discount,
		items: data.items.map((item) => {
			const numbers = decimals(item);
			if (!numbers) throw new RangeError(UNCHECKED);
			return {
				catalog_item_id: item.catalog_item_id,
				name: item.name,
				description: item.description || null,
				unit: item.unit,
				...numbers
			};
		})
	};
}

/** Só os números, para a prévia. Com um pela metade, diz em qual item, contando do zero. */
export function previewBody(
	typed: Pick<BudgetData, 'items' | 'discount_kind' | 'discount_value'>
): { body: Schemas['PreviewInput'] } | { incomplete: number | 'discount' } {
	const items: Schemas['PreviewInput']['items'] = [];
	for (const [position, item] of typed.items.entries()) {
		const numbers = decimals(item);
		if (!numbers) return { incomplete: position };
		items.push(numbers);
	}
	const discount = readDiscount(typed);
	return discount ? { body: { ...discount, items } } : { incomplete: 'discount' };
}

/** De `items.36.unit_price` para a linha 36 e o campo dela. Um erro do item inteiro fica em `''`. */
export function itemErrors(errors: Record<string, string>): {
	top: Record<string, string>;
	rows: Map<number, Record<string, string>>;
} {
	const top: Record<string, string> = {};
	const found: [number, string, string][] = [];
	for (const [field, message] of Object.entries(errors)) {
		const match = /^items\.(\d+)(?:\.(.+))?$/.exec(field);
		if (match) found.push([Number(match[1]), match[2] ?? '', message]);
		else top[field] = message;
	}
	const rows = new Map<number, Record<string, string>>();
	for (const [row, field, message] of found.sort(([a], [b]) => a - b)) {
		rows.set(row, { ...rows.get(row), [field]: message });
	}
	return { top, rows };
}
