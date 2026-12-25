import { readListQuery } from '#lib/features/records/list-query.js';
import { CATALOG_KINDS } from '#lib/schemas/catalog.js';
import { apiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { PageServerLoad } from './$types';

/** Quem cadastrou ou excluiu um item volta para a lista, com isto no endereço. */
const DONE = [
	['cadastrado', 'Item cadastrado'],
	['excluido', 'Item excluído']
] as const;

export const load: PageServerLoad = async (event) => {
	const query = readListQuery(event.url, CATALOG_KINDS);
	const result = await apiFor(event).GET('/v1/t/{slug}/catalog', {
		params: {
			path: { slug: event.params.slug },
			query: { ...query, q: query.q || undefined }
		}
	});
	if (!result.data) failLoad(event, result);
	const done = DONE.find(([name]) => event.url.searchParams.get(name) === '1')?.[1];
	return { items: result.data, query, done };
};
