/** Só para testes: os três planos, como a API os lista. */
import type { Plan, Subscription } from './plan.js';

const plan = (
	key: string,
	name: string,
	price_monthly: string,
	[max_members, max_customers, max_proposals_month]: [number, number, number | null]
): Plan => ({ key, name, price_monthly, max_members, max_customers, max_proposals_month });

export const FREE = plan('free', 'Grátis', '0.00', [2, 50, 10]);
export const PROFESSIONAL = plan('professional', 'Profissional', '39.00', [5, 1000, 100]);
export const TEAM = plan('team', 'Equipe', '99.00', [20, 10_000, null]);
export const PLANS = [FREE, PROFESSIONAL, TEAM];

export const subscriptionTo = (
	current: Plan,
	usage: Partial<Subscription['usage']> = {},
	next?: Plan
): Subscription => ({
	plan: current,
	usage: { members: 1, customers: 0, proposals: 0, ...usage },
	next: next ? { plan: next.key, name: next.name, on: '2027-02-01' } : null,
	next_month: '2027-02-01'
});
