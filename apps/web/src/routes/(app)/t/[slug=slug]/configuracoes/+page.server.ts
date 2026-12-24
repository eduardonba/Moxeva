import { error } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { FORBIDDEN_MESSAGE } from '#lib/config/messages.js';
import { tenantSchema } from '#lib/schemas/tenant.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ parent }) => {
	const { tenant } = await parent();
	if (!tenant.permissions.includes('tenant.update')) error(403, FORBIDDEN_MESSAGE);
	return {
		form: await superValidate<{ name: string }, FormMessage>(
			{ name: tenant.name },
			zod4(tenantSchema)
		)
	};
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<{ name: string }, FormMessage>(
			event.request,
			zod4(tenantSchema)
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).PATCH('/v1/t/{slug}', {
			params: { path: { slug: event.params.slug } },
			body: form.data
		});
		if (!result.response.ok) return applyProblem(event, form, result);
		form.message = { kind: 'success', text: 'Nome da empresa atualizado' };
		return { form };
	}
};
