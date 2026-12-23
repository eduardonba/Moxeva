import { redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { newPasswordSchema } from '#lib/schemas/auth.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { failLoad } from '#lib/server/api/problem.js';
import { clearSessionCookie } from '#lib/server/auth/cookie.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

const tokenOf = (url: URL) => url.searchParams.get('token') ?? '';

/** Abrir a página não gasta o link: leitores de e-mail costumam abrir links sozinhos. */
export const load: PageServerLoad = async (event) => {
	const result = await apiFor(event).POST('/v1/auth/password-reset/inspect', {
		body: { token: tokenOf(event.url) }
	});
	const form = await superValidate<{ password: string }, FormMessage>(zod4(newPasswordSchema));
	if (result.response.ok) return { form, validLink: true };
	if (result.response.status === 404) return { form, validLink: false };
	failLoad(event, result);
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<{ password: string }, FormMessage>(
			event.request,
			zod4(newPasswordSchema)
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).POST('/v1/auth/password-reset/complete', {
			body: { token: tokenOf(event.url), ...form.data }
		});
		if (!result.response.ok) return applyProblem(event, form, result);
		// Trocar a senha encerra todas as sessões, inclusive a que estivesse aberta aqui.
		clearSessionCookie(event.cookies);
		redirect(303, '/entrar?aviso=senha-alterada');
	}
};
