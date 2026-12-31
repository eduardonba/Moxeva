import { STATE_OPTIONS } from '#lib/features/platform/platform.js';
import { readListQuery } from '#lib/features/records/list-query.js';
import { adminApiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { PageServerLoad } from './$types';

const STATES = STATE_OPTIONS.map(({ value }) => value);

export const load: PageServerLoad = async (event) => {
	const api = adminApiFor(event);
	const plans = await api.GET('/v1/plans');
	if (!plans.data) failLoad(event, plans);
	const query = readListQuery(
		event.url,
		plans.data.map(({ key }) => key),
		STATES
	);
	const result = await api.GET('/v1/admin/tenants', {
		params: {
			query: { q: query.q || undefined, plan: query.kind, state: query.state, page: query.page }
		}
	});
	if (!result.data) failLoad(event, result);
	return { tenants: result.data, plans: plans.data, query };
};
