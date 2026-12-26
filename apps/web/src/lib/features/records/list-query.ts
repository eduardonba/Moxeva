/** Busca, filtros e página de uma lista de cadastros, como aparecem no endereço da página. */
import { pageFrom } from '#lib/utils/pagination.js';
import { isUuid } from '#lib/utils/uuid.js';

/** O máximo que a API aceita. */
const MAX_SEARCH_CHARS = 120;

export interface ListFilter<K extends string = string> {
	q: string;
	/** Sem valor, todos os tipos. */
	kind: K | undefined;
	/** Só os arquivados. Sem isto, só os ativos. */
	archived: boolean;
	/** Só os deste cliente. Existe na lista de orçamentos, que não tem tipos. */
	customer?: string;
}

/** O que falta ou não vale vira o padrão: o endereço pode ter sido escrito à mão. */
export function readListQuery<K extends string>(
	{ searchParams }: URL,
	kinds: readonly K[] = []
): ListFilter<K> & { page: number } {
	const typed = (searchParams.get('busca') ?? '').trim();
	const customer = searchParams.get('cliente') ?? '';
	return {
		q: [...typed].slice(0, MAX_SEARCH_CHARS).join(''),
		kind: kinds.find((kind) => kind === searchParams.get('tipo')),
		archived: searchParams.get('arquivados') === '1',
		page: pageFrom(searchParams),
		...(kinds.length === 0 && isUuid(customer) ? { customer } : {})
	};
}

/** Endereço de uma página da lista, com a mesma busca e os mesmos filtros. */
export function listHref(
	address: string,
	{ q, kind, archived, customer }: ListFilter,
	page: number
): string {
	const params = new URLSearchParams();
	if (customer) params.set('cliente', customer);
	if (q) params.set('busca', q);
	if (kind) params.set('tipo', kind);
	if (archived) params.set('arquivados', '1');
	if (page > 1) params.set('pagina', String(page));
	return params.size ? `${address}?${params.toString()}` : address;
}

/** A mesma lista sem a busca e os filtros. O cliente fica: é de quem a lista é. */
export const clearedHref = (address: string, { customer }: ListFilter): string =>
	listHref(address, { q: '', kind: undefined, archived: false, customer }, 1);
