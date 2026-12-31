/** Só para testes: uma empresa e um registro, como a API os manda para a administração. */
import { FREE } from '#lib/features/billing/plan.fixture.js';
import type { PlatformAuditEntry, PlatformTenant } from './platform.js';

export const ADMIN = { name: 'Rui', email: 'rui@exemplo.com', open: true };

export const tenantWith = (more: Partial<PlatformTenant> = {}): PlatformTenant => ({
	slug: 'atelie-lume',
	name: 'Ateliê Lume',
	created_at: '2026-12-01T15:00:00Z',
	plan: FREE,
	next_plan: null,
	usage: { members: 1, customers: 3, proposals: 2 },
	suspension: null,
	owners: [{ name: 'Ana', email: 'ana@exemplo.com' }],
	...more
});

export const SUSPENDED = tenantWith({
	suspension: { reason: 'court_order', since: '2027-01-12T15:00:00Z' }
});

export const entryWith = (more: Partial<PlatformAuditEntry> = {}): PlatformAuditEntry => ({
	at: '2027-01-12T15:00:00Z',
	by: 'Rui',
	action: 'platform.login',
	person: null,
	tenant: null,
	plan_change: null,
	reason: null,
	previous_reason: null,
	...more
});

export const pageOf = <T>(items: T[], more = {}) => ({
	items,
	page: 1,
	page_size: 25,
	total: items.length,
	...more
});
