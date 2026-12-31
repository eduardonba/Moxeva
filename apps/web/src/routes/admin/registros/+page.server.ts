import { adminApiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import { pageFrom } from '#lib/utils/pagination.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const result = await adminApiFor(event).GET('/v1/admin/audit', {
		params: { query: { page: pageFrom(event.url.searchParams) } }
	});
	if (!result.data) failLoad(event, result);
	return { audit: result.data };
};
