/** Só para testes: um registro com tudo vazio, e o que cada teste precisa mudar. */
import type { AuditEntry, AuditPage } from './audit.js';

export const ENTRY_ID = '01a29fd5-236a-75ed-9575-d0b687496e01';
export const TARGET_ID = '01a29fd5-236a-75ed-9575-d0b687496e02';

type Target = NonNullable<AuditEntry['target']>;
interface Changes extends Partial<Omit<AuditEntry, 'target' | 'details'>> {
	target?: Partial<Target> & Pick<Target, 'kind'>;
	details?: Partial<AuditEntry['details']>;
}

export const auditEntry = ({ target, details, ...entry }: Changes = {}): AuditEntry => ({
	id: ENTRY_ID,
	at: '2026-12-26T01:30:00Z',
	by: 'Ana',
	action: 'tenant.created',
	target: target ? { id: null, name: null, number: null, version: null, ...target } : null,
	details: {
		fields: [],
		number: null,
		version: null,
		copied_from: null,
		replaced: null,
		role: null,
		permission: null,
		decision: null,
		amount: null,
		invitations_revoked: null,
		role_change: null,
		name_change: null,
		total_change: null,
		price_change: null,
		plan_change: null,
		starts_on: null,
		suspension_reason: null,
		reason_changed: false,
		...details
	},
	...entry
});

export const auditPage = (more: Partial<AuditPage> = {}): AuditPage => ({
	items: [],
	next: null,
	people: [],
	...more
});
