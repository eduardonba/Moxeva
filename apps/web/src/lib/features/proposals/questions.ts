/**
 * O que cada ação sem volta pergunta antes. Vale na janela e, sem JavaScript, na própria página.
 */
import type { ButtonVariant } from '#lib/components/ui/button/variants.js';
import type { components } from '#lib/api/schema.js';
import type { ProposalDetails } from './proposal.js';

export interface Question {
	action: `?/${string}`;
	fields?: Record<string, string>;
	title: string;
	description: string;
	confirmLabel: string;
	confirmVariant?: ButtonVariant;
	dismissLabel: string;
}

const dismissLabel = 'Voltar';

export const REPLACE_LINK: Question = {
	action: '?/trocar-link',
	title: 'Trocar o link?',
	description: 'O link atual para de funcionar na hora. Você precisa mandar o novo ao cliente.',
	confirmLabel: 'Trocar link',
	dismissLabel
};

export const CANCEL: Question = {
	action: '?/cancelar',
	title: 'Cancelar a proposta?',
	description: 'O cliente não poderá mais abrir nem responder. Não dá para desfazer.',
	confirmLabel: 'Cancelar proposta',
	dismissLabel
};

export const DELETE_DRAFT: Question = {
	action: '?/excluir',
	title: 'Excluir este rascunho?',
	description: 'Os textos dele se perdem, e não dá para desfazer. O orçamento continua como está.',
	confirmLabel: 'Excluir rascunho',
	dismissLabel
};

/** As revisões que a pessoa conferiu, como vão no formulário. */
export type SeenRevisions = { revision: string; budget_revision: string };

/** Se algo mudou depois do que a pessoa conferiu, a API recusa. */
export function sendQuestion(
	{ revision, budget_revision, live }: ProposalDetails,
	seen: SeenRevisions = { revision: String(revision), budget_revision: String(budget_revision) }
): Question {
	const replaced =
		live && live.state !== 'approved'
			? ` A versão ${live.version} deixa de valer na hora, e o link dela para de funcionar.`
			: '';
	return {
		action: '?/enviar',
		fields: seen,
		title: 'Gerar o link da proposta?',
		description: `Depois disso, textos, itens e valores não mudam mais. Para corrigir, você cria outra versão.${replaced}`,
		confirmLabel: 'Gerar link',
		confirmVariant: 'primary',
		dismissLabel
	};
}

export type AnswerFields = { decision: components['schemas']['Decision']; note: string };

export const answerQuestion = ({ decision, note }: AnswerFields): Question => ({
	action: '?/responder',
	fields: { decision, note },
	title: `Registrar como ${decision === 'approved' ? 'aprovada' : 'recusada'}?`,
	description: 'Fica registrado que foi você, e não o cliente, quem marcou. Não dá para desfazer.',
	confirmLabel: decision === 'approved' ? 'Registrar aprovação' : 'Registrar recusa',
	confirmVariant: 'primary',
	dismissLabel
});
