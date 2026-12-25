import { error, redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { FORBIDDEN_MESSAGE } from '#lib/config/messages.js';
import { catalogSchema, toCatalogBody, type CatalogData } from '#lib/schemas/catalog.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ parent }) => {
	const { tenant } = await parent();
	if (!tenant.permissions.includes('catalog.write')) error(403, FORBIDDEN_MESSAGE);
	const start = { unit: 'un' };
	return {
		form: await superValidate<CatalogData, FormMessage>(start, zod4(catalogSchema), {
			errors: false
		})
	};
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<CatalogData, FormMessage>(event.request, zod4(catalogSchema));
		if (!form.valid) return refuse(form);
		const { slug } = event.params;
		const result = await apiFor(event).POST('/v1/t/{slug}/catalog', {
			params: { path: { slug } },
			body: toCatalogBody(form.data)
		});
		if (!result.response.ok) return applyProblem(event, form, result);
		redirect(303, `/t/${slug}/catalogo?cadastrado=1`);
	}
};
