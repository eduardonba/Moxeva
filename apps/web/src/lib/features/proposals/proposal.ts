/** Regras e textos da proposta que não dependem da tela. */
import type { components } from '#lib/api/schema.js';
import type { ProposalData } from '#lib/schemas/proposal.js';
import type { DescribedField } from '#lib/utils/api-form.js';
import { formatDate, formatDateTime, formatDay } from '#lib/utils/format.js';

type Schemas = components['schemas'];

export type ProposalDetails = Schemas['ProposalDetails'];
export type ProposalSummary = Schemas['ProposalSummary'];
type Answer = Schemas['ProposalAnswer'];

/** Proposta da API como nos campos da tela. */
export const toProposalForm = (proposal: ProposalDetails): ProposalData => ({
	title: proposal.title,
	intro: proposal.intro ?? '',
	terms: proposal.terms ?? '',
	valid_until: proposal.valid_until ?? '',
	revision: proposal.revision
});

/** Os campos do rascunho como a pessoa os lê, para mostrar o que alguém mudou. */
export const describeProposal = (data: ProposalData): DescribedField[] => [
	{ label: 'Título', value: data.title },
	{ label: 'Apresentação', value: data.intro },
	{ label: 'Condições', value: data.terms },
	{ label: 'Validade', value: data.valid_until && formatDay(data.valid_until) }
];

/** Dia e hora no meio de uma frase. Ex.: "25/12/2026 14:30". */
export const momentOf = (instant: string): string => formatDateTime(instant).replace(',', '');

const RESULT = { approved: 'Aprovada', rejected: 'Recusada' } as const;
const byLink = ({ decision, name }: Answer) => `${RESULT[decision]} pelo link por ${name ?? ''}`;

/** Uma linha do histórico. Quem respondeu está na resposta, e não no evento. */
export function describeProposalEvent(
	{ type, by }: Schemas['ProposalEvent'],
	answer: Answer | null
): string {
	const who = by ?? 'Alguém que saiu';
	switch (type) {
		case 'sent':
			return `${who} enviou a proposta.`;
		case 'link_replaced':
			return `${who} trocou o link.`;
		case 'viewed':
			return 'O cliente abriu a proposta pela primeira vez.';
		case 'approved':
		case 'rejected':
			if (answer?.by_client) return `${byLink({ ...answer, decision: type })}.`;
			return `${who} registrou a ${type === 'approved' ? 'aprovação' : 'recusa'}.`;
		case 'canceled':
			return `${who} cancelou a proposta.`;
		case 'superseded':
			return `${who} enviou uma versão nova no lugar desta.`;
		case 'expired':
			return 'A proposta venceu.';
	}
}

/** O que a empresa registrou nunca aparece como resposta do cliente. */
export const describeAnswer = (answer: Answer): string =>
	answer.by_client
		? `${byLink(answer)} em ${momentOf(answer.at)}.`
		: `Resposta registrada por ${answer.name ?? 'alguém que saiu'} em ${momentOf(answer.at)}. O cliente não respondeu pelo link.`;

/** De quem é a decisão de aprovar, na página do orçamento. */
export const describeApproval = ({ by_client, name, at }: Answer): string =>
	by_client
		? `Este é o conteúdo que o cliente aprovou em ${formatDate(at)}.`
		: `Este é o conteúdo que ${name ?? 'alguém que saiu'} registrou como aprovado em ${formatDate(at)}.`;
