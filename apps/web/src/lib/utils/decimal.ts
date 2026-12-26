/**
 * Quantidades e percentuais digitados pela pessoa. A regra é a do dinheiro: vírgula é decimal, e
 * ponto só separa milhares, em grupos de 3. Formato ambíguo é recusado, nunca adivinhado.
 */
import { parseMoneyInput } from './money.js';

const QUANTITY_PATTERN = /^(\d+|\d{1,3}(?:\.\d{3})+)(?:,(\d{1,3}))?$/;
const MAX_WHOLE_DIGITS = 9;

/** "1.234,5" → "1234.5". Sem os zeros à direita, como a API devolve. */
function readQuantity(text: string): string | null {
	const match = QUANTITY_PATTERN.exec(text.trim());
	if (!match) return null;
	const whole = match[1].replaceAll('.', '').replace(/^0+(?=\d)/, '');
	if (whole.length > MAX_WHOLE_DIGITS) return null;
	const places = (match[2] ?? '').replace(/0+$/, '');
	return places ? `${whole}.${places}` : whole;
}

/** Texto do campo → decimal da API. Inválido, zero ou grande demais → null. */
export function parseQuantity(text: string): string | null {
	const quantity = readQuantity(text);
	return quantity === '0' ? null : quantity;
}

/** Por que a quantidade não vale e como corrigir. Sem valor quando ela vale. */
export function quantityError(text: string): string | undefined {
	if (parseQuantity(text) !== null) return undefined;
	const typed = text.trim();
	if (!typed) return 'Informe a quantidade.';
	if (readQuantity(typed) === '0') return 'Use uma quantidade maior que zero.';
	if (/^\d+\.\d{1,2}$/.test(typed)) return `Use vírgula: ${typed.replace('.', ',')}.`;
	if (/^[\d.]+,\d{4,}$/.test(typed)) return 'Use no máximo 3 casas depois da vírgula.';
	return 'Digite uma quantidade como 1,5.';
}

const quantityFormatter = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 3 });

/** Decimal da API → texto do campo. Ex.: "1500.5" → "1.500,5". */
export const formatQuantity = (decimal: string): string =>
	quantityFormatter.format(decimal as `${number}`);

/** "7,5%" → "7.50". Só de 0 a 100, com até 2 casas. */
export function parsePercent(text: string): string | null {
	if (text.includes('R$')) return null;
	const percent = parseMoneyInput(text.trim().replace(/\s*%$/, ''));
	// Compara os dígitos, e não números: 100,01 já passa.
	if (percent === null || (percent.length > 5 && percent !== '100.00')) return null;
	return percent;
}
