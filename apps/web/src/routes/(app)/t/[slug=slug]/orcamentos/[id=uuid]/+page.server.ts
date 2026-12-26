import { redirect } from '@sveltejs/kit';
import { apiFor } from '#lib/server/api/client.js';
import { isConfirmed, notice } from '#lib/server/api/notice.js';
import { failLoad } from '#lib/server/api/problem.js';
import { pageFrom } from '#lib/utils/pagination.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const api = apiFor(event);
	const path = event.params;
	const [budget, history] = await Promise.all([
		api.GET('/v1/t/{slug}/budgets/{id}', { params: { path } }),
		api.GET('/v1/t/{slug}/budgets/{id}/history', {
			params: { path, query: { page: pageFrom(event.url.searchParams) } }
		})
	]);
	if (!budget.data) failLoad(event, budget);
	if (!history.data) failLoad(event, history);
	return { budget: budget.data, history: history.data };
};

export const actions: Actions = {
	duplicar: async (event) => {
		const result = await apiFor(event).POST('/v1/t/{slug}/budgets/{id}/duplicate', {
			params: { path: event.params }
		});
		if (!result.data) return notice(event, result, 'orcamento', '');
		redirect(303, `/t/${event.params.slug}/orcamentos/${result.data.id}`);
	},
	arquivar: async (event) => {
		const result = await apiFor(event).POST('/v1/t/{slug}/budgets/{id}/archive', {
			params: { path: event.params }
		});
		return notice(event, result, 'orcamento', 'Orçamento arquivado');
	},
	desarquivar: async (event) => {
		const result = await apiFor(event).POST('/v1/t/{slug}/budgets/{id}/restore', {
			params: { path: event.params }
		});
		return notice(event, result, 'orcamento', 'Orçamento desarquivado');
	},
	excluir: async (event) => {
		if (!(await isConfirmed(event.request))) {
			return { place: 'orcamento' as const, confirming: true };
		}
		const result = await apiFor(event).DELETE('/v1/t/{slug}/budgets/{id}', {
			params: { path: event.params }
		});
		if (!result.response.ok) return notice(event, result, 'orcamento', '');
		redirect(303, `/t/${event.params.slug}/orcamentos?excluido=1`);
	}
};
