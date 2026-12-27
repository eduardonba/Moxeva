/** Textos e validade do rascunho de uma proposta. Os itens são os do orçamento. */
import type { components } from '#lib/api/schema.js';
import { dayField, longText, requiredText, revisionField } from './record-fields.js';
import { z } from './zod.js';

export const proposalSchema = z.object({
	title: requiredText(120, 'Informe o título.'),
	intro: longText(5000),
	terms: longText(10_000),
	valid_until: dayField,
	revision: revisionField
});

export type ProposalData = z.output<typeof proposalSchema>;

export const toProposalBody = (data: ProposalData): components['schemas']['ProposalUpdate'] => ({
	revision: data.revision,
	proposal: {
		title: data.title,
		intro: data.intro || null,
		terms: data.terms || null,
		valid_until: data.valid_until || null
	}
});
