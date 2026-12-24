import { redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { tenantSchema } from '#lib/schemas/tenant.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { relaySessionCookie } from '#lib/server/auth/cookie.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async () => ({
	form: await superValidate<{ name: string }, FormMessage>(zod4(tenantSchema))
});

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<{ name: string }, FormMessage>(
			event.request,
			zod4(tenantSchema)
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).POST('/v1/tenants', { body: form.data });
		if (!result.data) return applyProblem(event, form, result);
		// Virar Dono aumenta o que a pessoa pode fazer, então a API troca o código da sessão.
		relaySessionCookie(event.cookies, result.response);
		redirect(303, `/t/${result.data.slug}`);
	}
};
