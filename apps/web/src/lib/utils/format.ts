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

const TIME_ZONE = 'America/Sao_Paulo';
const dayMonthYear = new Intl.DateTimeFormat('pt-BR', {
	day: '2-digit',
	month: '2-digit',
	year: 'numeric',
	timeZone: TIME_ZONE
});
const dateTimeFormatter = new Intl.DateTimeFormat('pt-BR', {
	day: '2-digit',
	month: '2-digit',
	year: 'numeric',
	hour: '2-digit',
	minute: '2-digit',
	timeZone: TIME_ZONE
});

/** Dia de um instante, em São Paulo. Ex.: "2026-12-26T01:30:00Z" → "25/12/2026". */
export const formatDate = (instant: string): string => dayMonthYear.format(Date.parse(instant));

/** Dia e hora de um instante, em São Paulo. */
export const formatDateTime = (instant: string): string =>
	dateTimeFormatter.format(Date.parse(instant));

/** Dia sem horário, que não muda com o fuso. Ex.: "2027-01-31" → "31/01/2027". */
export const formatDay = (day: string): string => day.split('-').reverse().join('/');

const wholeFormatter = new Intl.NumberFormat('pt-BR');

/** Quantidade inteira. Ex.: 1000 → "1.000". */
export const formatWhole = (count: number): string => wholeFormatter.format(count);

/** Quantidade com o nome do que se conta. Ex.: "1 pessoa", "1.000 pessoas". */
export const formatCount = (count: number, one: string, many: string): string =>
	`${formatWhole(count)} ${count === 1 ? one : many}`;
