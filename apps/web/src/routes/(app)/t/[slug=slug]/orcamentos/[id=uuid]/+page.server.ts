import { redirect } from '@sveltejs/kit';
import { apiFor } from '#lib/server/api/client.js';
import { isConfirmed, notice } from '#lib/server/api/notice.js';
import { failLoad } from '#lib/server/api/problem.js';
import { openDraft } from '#lib/server/api/proposals.js';
import { pageFrom } from '#lib/utils/pagination.js';
import type { Actions, PageServerLoad, PageServerLoadEvent } from './$types';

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
	const approved = budget.data.locked
		? budget.data.proposals.find(({ state }) => state === 'approved')
		: undefined;
	return {
		budget: budget.data,
		history: history.data,
		/** De quem é a aprovação, quando o que a página mostra é o conteúdo aprovado. */
		approval: approved && (await readAnswer(event, approved.id))
	};
};

async function readAnswer(event: PageServerLoadEvent, id: string) {
	const result = await apiFor(event).GET('/v1/t/{slug}/proposals/{id}', {
		params: { path: { slug: event.params.slug, id } }
	});
	if (!result.data) failLoad(event, result);
	return result.data.answer;
}

export const actions: Actions = {
	proposta: (event) => openDraft(event, event.params, 'orcamento'),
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
