/** Filtros e ponto da lista da auditoria, como aparecem no endereço da página. */
import { isUuid } from '#lib/utils/uuid.js';
import { SUBJECTS, type Subject } from './audit.js';

export interface AuditQuery {
	/** Um registro feito pela pessoa: é assim que a API sabe de quem se trata. */
	person?: string;
	subject?: Subject;
	/** Dias, como `2027-01-31`. */
	from?: string;
	to?: string;
	/** Só o que veio antes deste registro. */
	before?: string;
}

/** Um dia que existe, nos anos que a API aceita. */
function dayFrom(typed: string | null): string | undefined {
	if (!typed || !/^2\d{3}-\d\d-\d\d$/.test(typed)) return undefined;
	const date = new Date(`${typed}T00:00:00Z`);
	return !Number.isNaN(date.getTime()) && date.toISOString().startsWith(typed) ? typed : undefined;
}

const recordFrom = (typed: string | null): string | undefined =>
	typed && isUuid(typed) ? typed : undefined;

/** O que falta ou não vale é ignorado: o endereço pode ter sido escrito à mão. */
export const readAuditQuery = ({ searchParams }: URL): AuditQuery => ({
	person: recordFrom(searchParams.get('pessoa')),
	subject: SUBJECTS.find(({ value }) => value === searchParams.get('assunto'))?.value,
	from: dayFrom(searchParams.get('de')),
	to: dayFrom(searchParams.get('ate')),
	before: recordFrom(searchParams.get('antes'))
});

/** Endereço da lista com estes filtros. Sem `before`, começa das mais recentes. */
export function auditHref(address: string, query: AuditQuery): string {
	const params = new URLSearchParams();
	if (query.person) params.set('pessoa', query.person);
	if (query.subject) params.set('assunto', query.subject);
	if (query.from) params.set('de', query.from);
	if (query.to) params.set('ate', query.to);
	if (query.before) params.set('antes', query.before);
	return params.size ? `${address}?${params.toString()}` : address;
}
