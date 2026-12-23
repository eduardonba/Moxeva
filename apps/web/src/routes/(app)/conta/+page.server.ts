import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { nameSchema } from '#lib/schemas/auth.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { requireMe } from '#lib/server/auth/require.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals }) => {
	const { name } = requireMe(locals);
	return { form: await superValidate<{ name: string }, FormMessage>({ name }, zod4(nameSchema)) };
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<{ name: string }, FormMessage>(
			event.request,
			zod4(nameSchema)
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).PATCH('/v1/me', { body: form.data });
		if (!result.response.ok) return applyProblem(event, form, result);
		form.message = { kind: 'success', text: 'Nome atualizado' };
		return { form };
	}
};
