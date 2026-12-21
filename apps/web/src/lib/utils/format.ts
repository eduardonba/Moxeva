/**
 * Formatação de valores para exibição em pt-BR.
 *
 * Valores monetários chegam da API como string decimal (ex.: "1234.50"), nunca como float,
 * para preservar a precisão. O Intl.NumberFormat aceita a string diretamente, sem convertê-la
 * para número. Nenhum cálculo financeiro é feito no frontend: os totais vêm da API.
 */

const DECIMAL_PATTERN = /^-?\d+(\.\d+)?$/;

const currencyFormatters = new Map<string, Intl.NumberFormat>();

function currencyFormatter(currency: string): Intl.NumberFormat {
	let formatter = currencyFormatters.get(currency);
	if (!formatter) {
		formatter = new Intl.NumberFormat('pt-BR', {
			style: 'currency',
			currency,
			minimumFractionDigits: 2,
			maximumFractionDigits: 2
		});
		currencyFormatters.set(currency, formatter);
	}
	return formatter;
}

/** Formata um valor decimal (string vinda da API) como moeda. Ex.: "1234.5" → "R$ 1.234,50". */
export function formatCurrency(amount: string, currency = 'BRL'): string {
	if (!DECIMAL_PATTERN.test(amount)) {
		throw new RangeError(`Valor monetário inválido: "${amount}"`);
	}
	return currencyFormatter(currency).format(amount as `${number}`);
}

const decimalFormatter = new Intl.NumberFormat('pt-BR', {
	minimumFractionDigits: 2,
	maximumFractionDigits: 2
});

/** Formata um valor decimal (string) sem símbolo de moeda. Ex.: "1234.5" → "1.234,50". */
export function formatDecimal(amount: string): string {
	if (!DECIMAL_PATTERN.test(amount)) {
		throw new RangeError(`Valor decimal inválido: "${amount}"`);
	}
	return decimalFormatter.format(amount as `${number}`);
}
