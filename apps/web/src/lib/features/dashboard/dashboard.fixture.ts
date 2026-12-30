/** Só para testes. */
import type { Activity, Dashboard, Point } from './dashboard.js';

/** Os 30 dias até 26/12/2026, com valores só em alguns. */
export const DAYS: Point[] = Array.from({ length: 30 }, (_, index) => ({
	day: new Date(Date.UTC(2026, 10, 27 + index)).toISOString().slice(0, 10),
	sent: index % 7 === 0 ? `${index + 1}250.50` : '0.00',
	approved: index % 9 === 0 ? `${index + 1}100.00` : '0.00'
}));

export const activity = (changes: Partial<Activity> = {}): Activity => ({
	kind: 'approved',
	at: '2026-12-26T15:30:00Z',
	number: 12,
	customer: 'Ateliê Lume',
	by_company: false,
	budget_id: '01a29fd5-236a-75ed-9575-d0b687496ed5',
	proposal_id: '01a29fd5-236a-75ed-9575-d0b687496ed6',
	...changes
});

export const dashboard = (changes: Partial<Dashboard> = {}): Dashboard => ({
	started: true,
	customers: 1234,
	budgets: { count: 8, total: '15000.00' },
	open: { count: 3, total: '4200.50' },
	approved: { count: 2, total: '3100.00' },
	closed: 3,
	conversion: 67,
	points: DAYS,
	activities: [activity()],
	...changes
});
