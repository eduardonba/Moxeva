import { redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describeItem, toCatalogForm } from '#lib/features/catalog/item.js';
import { catalogSchema, toCatalogBody, type CatalogData } from '#lib/schemas/catalog.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse, refuseStale } from '#lib/server/api/form.js';
import { isConfirmed, notice } from '#lib/server/api/notice.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [{ tenant }, result] = await Promise.all([
		event.parent(),
		apiFor(event).GET('/v1/t/{slug}/catalog/{id}', { params: { path: event.params } })
	]);
	if (!result.data) failLoad(event, result);
	const item = result.data;
	/** Só para quem pode mudar. */
	const form = tenant.permissions.includes('catalog.write')
		? await superValidate<CatalogData, FormMessage>(toCatalogForm(item), zod4(catalogSchema), {
				errors: false
			})
		: undefined;
	return { item, form };
};

export const actions: Actions = {
	salvar: async (event) => {
		const form = await superValidate<CatalogData, FormMessage>(event.request, zod4(catalogSchema));
		if (!form.valid) return refuse(form);
		const api = apiFor(event);
		const params = { path: event.params };
		const result = await api.PUT('/v1/t/{slug}/catalog/{id}', {
			params,
			body: { revision: form.data.revision, item: toCatalogBody(form.data) }
		});
		if (result.error?.type === 'stale') {
			const current = await api.GET('/v1/t/{slug}/catalog/{id}', { params });
			if (!current.data) return applyProblem(event, form, current);
			return refuseStale(form, toCatalogForm(current.data), describeItem);
		}
		if (!result.data) return applyProblem(event, form, result);
		form.data = toCatalogForm(result.data);
		form.message = { kind: 'success', text: 'Item salvo' };
		return { form };
	},
	arquivar: async (event) => {
		const result = await apiFor(event).POST('/v1/t/{slug}/catalog/{id}/archive', {
			params: { path: event.params }
		});
		return notice(event, result, 'item', 'Item arquivado');
	},
	desarquivar: async (event) => {
		const result = await apiFor(event).POST('/v1/t/{slug}/catalog/{id}/restore', {
			params: { path: event.params }
		});
		return notice(event, result, 'item', 'Item desarquivado');
	},
	excluir: async (event) => {
		if (!(await isConfirmed(event.request))) {
			return { place: 'item' as const, confirming: true };
		}
		const result = await apiFor(event).DELETE('/v1/t/{slug}/catalog/{id}', {
			params: { path: event.params }
		});
		if (!result.response.ok) return notice(event, result, 'item', '');
		redirect(303, `/t/${event.params.slug}/catalogo?excluido=1`);
	}
};
