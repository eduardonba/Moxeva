import { redirect, type RequestEvent } from '@sveltejs/kit';
import { apiFor } from './client.js';
import { notice } from './notice.js';

/**
 * Cria a próxima versão da proposta de um orçamento e abre o rascunho dela. Se alguém já criou um,
 * abre o que existe.
 */
export async function openDraft<P extends string>(
	event: Parameters<typeof apiFor>[0] & Pick<RequestEvent, 'url'>,
	{ slug, id }: { slug: string; id: string },
	place: P
) {
	const result = await apiFor(event).POST('/v1/t/{slug}/budgets/{id}/proposals', {
		params: { path: { slug, id } }
	});
	const existing = result.error?.type === 'draft-exists' ? result.error.existing : undefined;
	const draft = result.data?.id ?? existing?.id;
	if (!draft) return notice(event, result, place, '');
	redirect(303, `/t/${slug}/propostas/${draft}`);
}
