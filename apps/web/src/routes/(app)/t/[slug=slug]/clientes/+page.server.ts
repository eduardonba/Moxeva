import { readListQuery } from '#lib/features/records/list-query.js';
import { CUSTOMER_KINDS } from '#lib/schemas/customer.js';
import { apiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const query = readListQuery(event.url, CUSTOMER_KINDS);
	const result = await apiFor(event).GET('/v1/t/{slug}/customers', {
		params: {
			path: { slug: event.params.slug },
			query: { ...query, q: query.q || undefined }
		}
	});
	if (!result.data) failLoad(event, result);
	return {
		customers: result.data,
		query,
		/** Quem excluiu um cliente volta para cá. */
		deleted: event.url.searchParams.get('excluido') === '1'
	};
};
