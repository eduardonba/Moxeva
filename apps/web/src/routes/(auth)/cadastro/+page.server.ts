import { redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { homePath } from '#lib/features/tenants/home.js';
import { emailSchema } from '#lib/schemas/auth.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals }) => {
	if (locals.session.kind === 'active') redirect(303, homePath(locals.session.me));
	return { form: await superValidate<{ email: string }, FormMessage>(zod4(emailSchema)) };
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<{ email: string }, FormMessage>(
			event.request,
			zod4(emailSchema)
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).POST('/v1/auth/signup', { body: form.data });
		if (!result.response.ok) return applyProblem(event, form, result);
		form.message = { kind: 'link-sent', email: form.data.email };
		return { form };
	}
};
