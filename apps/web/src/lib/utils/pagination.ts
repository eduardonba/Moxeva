/**
 * Itens da paginação: no máximo 7, sempre com a primeira e a última página,
 * e reticências onde há páginas escondidas.
 */
export type PageItem = number | 'ellipsis';

const MAX_ITEMS = 7;

const range = (from: number, to: number) =>
	Array.from({ length: to - from + 1 }, (_, i) => from + i);

export function getPageItems(current: number, total: number): PageItem[] {
	if (!Number.isInteger(total) || total < 1) throw new RangeError(`Total inválido: ${total}`);
	if (!Number.isInteger(current) || current < 1 || current > total) {
		throw new RangeError(`Página ${current} fora de 1..${total}`);
	}
	if (total <= MAX_ITEMS) return range(1, total);
	if (current <= 4) return [...range(1, 5), 'ellipsis', total];
	if (current >= total - 3) return [1, 'ellipsis', ...range(total - 4, total)];
	return [1, 'ellipsis', current - 1, current, current + 1, 'ellipsis', total];
}

/** Página pedida no endereço. Digitado errado, abre a primeira; um número alto demais, a última. */
export function pageFrom(searchParams: Pick<URLSearchParams, 'get'>): number {
	const asked = searchParams.get('pagina') ?? '';
	return /^[1-9]\d{0,8}$/.test(asked) ? Number(asked) : 1;
}

/** Traz a página para dentro de 1..total (URL adulterada, filtro que encurtou a lista). */
export function clampPage(page: number, total: number): number {
	if (Number.isNaN(page)) return 1;
	return Math.min(total, Math.max(1, Math.trunc(page)));
}
