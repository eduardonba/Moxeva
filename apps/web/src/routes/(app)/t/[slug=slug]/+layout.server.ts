import { apiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { LayoutServerLoad } from './$types';

/** A API confere se a pessoa participa da empresa. Se não participa, a página não existe. */
export const load: LayoutServerLoad = async (event) => {
	const result = await apiFor(event).GET('/v1/t/{slug}', {
		params: { path: { slug: event.params.slug } }
	});
	if (result.data) return { tenant: result.data };
	failLoad(event, result);
};
