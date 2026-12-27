/** Textos da página que o cliente abre pelo link. */
import type { components } from '#lib/api/schema.js';
import { momentOf } from './proposal.js';

type Schemas = components['schemas'];

export type PublicProposal = Schemas['PublicProposal'];

/** O que a pessoa digitou numa resposta recusada, e por quê. */
export interface AnswerRefusal {
	name: string;
	note: string;
	errors?: { name?: string; note?: string };
	message?: string;
	/** O prazo acabou antes de a resposta chegar. */
	late?: true;
	/** Houve um envio sem retorno, que pode ter sido registrado. */
	unconfirmed?: true;
}

/** O pedido pode ter chegado, e só a volta dele ter se perdido. */
export const UNCONFIRMED =
	'Não foi possível confirmar se a resposta chegou. Toque de novo: ela só vale uma vez.';

/** O que a empresa registrou nunca aparece como resposta do cliente. */
export function describePublicAnswer(
	{ decision, by_client, name, at }: Schemas['PublicAnswer'],
	company: string
): string {
	const result = decision === 'approved' ? 'aprovada' : 'recusada';
	return by_client
		? `Proposta ${result} por ${name} em ${momentOf(at)}.`
		: `${company} registrou esta proposta como ${result} em ${momentOf(at)}.`;
}
