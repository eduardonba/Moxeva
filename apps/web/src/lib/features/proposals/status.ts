/** Status de uma proposta, na ordem do fluxo, e os rótulos exibidos. */
export const PROPOSAL_STATUSES = [
	'draft',
	'sent',
	'viewed',
	'approved',
	'rejected',
	'expired'
] as const;

export type ProposalStatus = (typeof PROPOSAL_STATUSES)[number];

export const PROPOSAL_STATUS_LABEL: Record<ProposalStatus, string> = {
	draft: 'Rascunho',
	sent: 'Enviada',
	viewed: 'Visualizada',
	approved: 'Aprovada',
	rejected: 'Rejeitada',
	expired: 'Expirada'
};
