/** Proposta de exemplo dos testes. */
import type { components } from '#lib/api/schema.js';
import type { ProposalDetails } from './proposal.js';

type Schemas = components['schemas'];
type DocumentItem = Schemas['DocumentItem'];

export const PROPOSAL_ID = '01a29fd5-236a-75ed-9575-d0b687496ed6';
export const BUDGET_ID = '01a29fd5-236a-75ed-9575-d0b687496ed5';
const CUSTOMER_ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';

export const documentItem = (changes: Partial<DocumentItem> = {}): DocumentItem => ({
	name: 'Instalação',
	description: null,
	unit: 'hora',
	quantity: '1.5',
	unit_price: '30.00',
	discount: null,
	total: '45.00',
	...changes
});

export const proposalDocument = (
	changes: Partial<Schemas['ProposalDocument']> = {}
): Schemas['ProposalDocument'] => ({
	format: 1,
	number: 12,
	version: 1,
	title: 'Reforma da loja',
	intro: null,
	terms: null,
	sent_on: '2026-12-24',
	valid_until: '2027-01-31',
	company: {
		name: 'Ateliê Lume',
		legal_name: null,
		document: null,
		email: null,
		phone: null,
		address: []
	},
	customer: { name: 'Ótica Central', document: null },
	items: [documentItem()],
	subtotal: '45.00',
	discount: null,
	discount_total: '0.00',
	total: '45.00',
	...changes
});

export const answer = (
	changes: Partial<Schemas['ProposalAnswer']> = {}
): Schemas['ProposalAnswer'] => ({
	decision: 'approved',
	by_client: true,
	name: 'Maria Souza',
	note: null,
	at: '2026-12-25T17:30:00Z',
	...changes
});

export const proposal = (changes: Partial<ProposalDetails> = {}): ProposalDetails => ({
	id: PROPOSAL_ID,
	budget_id: BUDGET_ID,
	number: 12,
	version: 1,
	state: 'draft',
	customer: { id: CUSTOMER_ID, name: 'Ótica Central', archived: false },
	title: 'Reforma da loja',
	intro: null,
	terms: null,
	valid_until: '2027-01-31',
	revision: 2,
	budget_revision: 3,
	budget_archived: false,
	document: proposalDocument(),
	live: null,
	sent_at: null,
	first_viewed_at: null,
	last_viewed_at: null,
	closed_at: null,
	answer: null,
	events: [],
	created_at: '2026-12-24T12:00:00Z',
	...changes
});

export const proposalSummary = (
	changes: Partial<Schemas['ProposalSummary']> = {}
): Schemas['ProposalSummary'] => ({
	id: PROPOSAL_ID,
	budget_id: BUDGET_ID,
	number: 12,
	version: 1,
	title: 'Reforma da loja',
	customer: { id: CUSTOMER_ID, name: 'Ótica Central', archived: false },
	state: 'sent',
	total: '45.00',
	valid_until: '2027-01-31',
	sent_at: '2026-12-24T12:00:00Z',
	created_at: '2026-12-24T12:00:00Z',
	budget_archived: false,
	...changes
});

export const publicAnswer = (
	changes: Partial<Schemas['PublicAnswer']> = {}
): Schemas['PublicAnswer'] => ({
	decision: 'approved',
	by_client: true,
	name: 'Maria Souza',
	at: '2026-12-25T17:30:00Z',
	...changes
});

/** Como o cliente a recebe pelo link. */
export const publicProposal = (
	changes: Partial<Schemas['PublicProposal']> = {}
): Schemas['PublicProposal'] => ({
	state: 'sent',
	company: 'Ateliê Lume',
	number: 12,
	valid_until: '2027-01-31',
	document: proposalDocument(),
	answer: null,
	viewing_as_member: false,
	logo: false,
	...changes
});
