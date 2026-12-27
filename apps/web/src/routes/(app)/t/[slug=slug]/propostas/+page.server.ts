import { PROPOSAL_FILTERS } from '#lib/features/proposals/status.js';
import { readListQuery } from '#lib/features/records/list-query.js';
import { apiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { PageServerLoad } from './$types';

const STATES = PROPOSAL_FILTERS.map(({ value }) => value);

export const load: PageServerLoad = async (event) => {
	const query = readListQuery(event.url, [], STATES);
	const { slug } = event.params;
	const proposals = await apiFor(event).GET('/v1/t/{slug}/proposals', {
		params: {
			path: { slug },
			query: { q: query.q || undefined, state: query.state, page: query.page }
		}
	});
	if (!proposals.data) failLoad(event, proposals);
	return {
		proposals: proposals.data,
		query,
		/** Quem excluiu um rascunho volta para cá. */
		deleted: event.url.searchParams.get('excluido') === '1'
	};
};
