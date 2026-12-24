import { redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { completeSignupSchema } from '#lib/schemas/auth.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { failLoad } from '#lib/server/api/problem.js';
import { relaySessionCookie } from '#lib/server/auth/cookie.js';
import { homeAfterSignIn } from '#lib/server/auth/session.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

type Signup = { name: string; password: string };

const tokenOf = (url: URL) => url.searchParams.get('token') ?? '';

/** Abrir a página não gasta o link: leitores de e-mail costumam abrir links sozinhos. */
export const load: PageServerLoad = async (event) => {
	const result = await apiFor(event).POST('/v1/auth/signup/inspect', {
		body: { token: tokenOf(event.url) }
	});
	const form = await superValidate<Signup, FormMessage>(zod4(completeSignupSchema));
	if (result.data) return { form, email: result.data.email };
	if (result.response.status === 404) return { form, email: null };
	failLoad(event, result);
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<Signup, FormMessage>(
			event.request,
			zod4(completeSignupSchema)
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).POST('/v1/auth/signup/complete', {
			body: { token: tokenOf(event.url), ...form.data }
		});
		if (!result.response.ok) return applyProblem(event, form, result);
		relaySessionCookie(event.cookies, result.response);
		redirect(303, await homeAfterSignIn(event));
	}
};
