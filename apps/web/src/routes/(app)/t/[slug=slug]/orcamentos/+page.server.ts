import { BUDGET_FILTERS } from '#lib/features/proposals/status.js';
import { readListQuery } from '#lib/features/records/list-query.js';
import { apiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { PageServerLoad } from './$types';

const STATES = BUDGET_FILTERS.map(({ value }) => value);

export const load: PageServerLoad = async (event) => {
	const query = readListQuery(event.url, [], STATES);
	const { slug } = event.params;
	const api = apiFor(event);
	const [budgets, customer] = await Promise.all([
		api.GET('/v1/t/{slug}/budgets', {
			params: {
				path: { slug },
				query: {
					q: query.q || undefined,
					customer: query.customer,
					state: query.state,
					archived: query.archived,
					page: query.page
				}
			}
		}),
		query.customer &&
			api.GET('/v1/t/{slug}/customers/{id}', { params: { path: { slug, id: query.customer } } })
	]);
	if (!budgets.data) failLoad(event, budgets);
	if (customer && !customer.data) failLoad(event, customer);
	const owner = customer ? customer.data : undefined;
	return {
		budgets: budgets.data,
		query,
		/** De quem são os orçamentos, quando a lista está filtrada. */
		customer: owner && { id: owner.id, name: owner.name, archived: owner.archived },
		/** Quem excluiu um orçamento volta para cá. */
		deleted: event.url.searchParams.get('excluido') === '1'
	};
};
