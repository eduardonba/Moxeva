import { redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { loginSchema } from '#lib/schemas/auth.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { relaySessionCookie } from '#lib/server/auth/cookie.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { safeRedirect } from '#lib/utils/redirect.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	const destination = safeRedirect(url.searchParams.get('voltar'));
	if (locals.session.kind === 'active') redirect(303, destination);
	return {
		form: await superValidate<Login, FormMessage>(zod4(loginSchema)),
		passwordChanged: url.searchParams.get('aviso') === 'senha-alterada'
	};
};

type Login = { email: string; password: string };

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<Login, FormMessage>(event.request, zod4(loginSchema));
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).POST('/v1/auth/login', { body: form.data });
		if (!result.response.ok) return applyProblem(event, form, result);
		relaySessionCookie(event.cookies, result.response);
		redirect(303, safeRedirect(event.url.searchParams.get('voltar')));
	}
};
