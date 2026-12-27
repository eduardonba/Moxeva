/** Situações de uma proposta, na ordem do fluxo, e os textos da tela. */
import type { components } from '#lib/api/schema.js';

type Schemas = components['schemas'];

export type ProposalStatus = Schemas['ProposalState'];

export const PROPOSAL_STATUSES = [
	'draft',
	'sent',
	'viewed',
	'approved',
	'rejected',
	'expired',
	'canceled'
] as const satisfies readonly ProposalStatus[];

export const PROPOSAL_STATUS_LABEL: Record<ProposalStatus, string> = {
	draft: 'Rascunho',
	sent: 'Enviada',
	viewed: 'Visualizada',
	approved: 'Aprovada',
	rejected: 'Recusada',
	expired: 'Vencida',
	canceled: 'Cancelada'
};

/** Orçamento ainda sem nenhuma versão. */
export const NO_PROPOSAL_LABEL = 'Sem proposta';

type Option<V extends string> = { value: V; label: string };

/** Opções do filtro da lista de propostas. */
export const PROPOSAL_FILTERS: readonly Option<Schemas['ProposalFilter']>[] = [
	{ value: 'open', label: 'Aguardando resposta' },
	...PROPOSAL_STATUSES.map((value) => ({ value, label: PROPOSAL_STATUS_LABEL[value] }))
];

/** Opções do filtro da lista de orçamentos. */
export const BUDGET_FILTERS: readonly Option<Schemas['BudgetFilter']>[] = [
	{ value: 'none', label: NO_PROPOSAL_LABEL },
	...PROPOSAL_FILTERS
];
