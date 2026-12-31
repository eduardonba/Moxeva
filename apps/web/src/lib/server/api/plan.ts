import type { RequestEvent } from '@sveltejs/kit';
import { limitNotice, type Resource } from '#lib/features/billing/plan.js';
import { apiFor } from './client.js';

type PlanEvent = Parameters<typeof apiFor>[0] & Pick<RequestEvent<{ slug: string }>, 'params'>;

/**
 * O que dizer a quem está perto de um limite do plano, ou nada. É só uma ajuda: se a consulta
 * falhar, a página abre sem o aviso, e a API confere o limite de qualquer jeito.
 */
export async function planNotice(
	event: PlanEvent,
	resource: Resource
): Promise<string | undefined> {
	const { data } = await apiFor(event).GET('/v1/t/{slug}/subscription', {
		params: { path: { slug: event.params.slug } }
	});
	return data && limitNotice(data, resource);
}
