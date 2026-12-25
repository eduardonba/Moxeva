/**
 * Entrada de valores em reais digitados pelo usuário.
 * Regra única e sem adivinhação: ponto é separador de milhar (em grupos de 3) e vírgula é
 * decimal (até 2 casas). Um ponto seguido de exatas 2 casas no fim, como na API, também é
 * decimal: milhar teria 3. Formato ambíguo é recusado, nunca reinterpretado.
 * O resultado é a string decimal canônica que a API espera (numeric(14,2)).
 */
import { formatDecimal } from './format.js';

const MAX_INTEGER_DIGITS = 12;
const MONEY_PATTERN = /^(\d+|\d{1,3}(?:\.\d{3})+)(?:,(\d{1,2}))?$/;
const CANONICAL_PATTERN = /^(\d+)\.(\d{2})$/;

/** "R$ 1.234,5" → "1234.50"; entrada inválida, negativa ou grande demais → null. */
export function parseMoneyInput(text: string): string | null {
	const cleaned = text.trim().replace(/^R\$\s*/, '');
	const match = MONEY_PATTERN.exec(cleaned) ?? CANONICAL_PATTERN.exec(cleaned);
	if (!match) return null;

	const integer = match[1].replaceAll('.', '').replace(/^0+(?=\d)/, '');
	if (integer.length > MAX_INTEGER_DIGITS) return null;

	const fraction = (match[2] ?? '').padEnd(2, '0');
	return `${integer}.${fraction}`;
}

/** Decimal canônico → texto do campo. Ex.: "1234.5" → "1.234,50". */
export function formatMoneyInput(decimal: string): string {
	return formatDecimal(decimal);
}
