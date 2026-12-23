import { fail } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { changePasswordSchema } from '#lib/schemas/auth.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { failLoad, readProblem, type Problem } from '#lib/server/api/problem.js';
import { relaySessionCookie } from '#lib/server/auth/cookie.js';
import { requireMe } from '#lib/server/auth/require.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad, RequestEvent } from './$types';

type Passwords = { current_password: string; new_password: string };

export const load: PageServerLoad = async (event) => {
	requireMe(event.locals);
	const result = await apiFor(event).GET('/v1/me/sessions');
	if (!result.data) failLoad(event, result);
	return {
		form: await superValidate<Passwords, FormMessage>(zod4(changePasswordSchema)),
		sessions: result.data,
		/** O mesmo instante no servidor e no navegador, para o texto não mudar ao carregar. */
		now: Date.now()
	};
};

export const actions: Actions = {
	senha: async (event) => {
		const form = await superValidate<Passwords, FormMessage>(
			event.request,
			zod4(changePasswordSchema)
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).PUT('/v1/me/password', { body: form.data });
		if (!result.response.ok) return applyProblem(event, form, result);
		// A senha nova troca também o identificador desta sessão.
		relaySessionCookie(event.cookies, result.response);
		form.data = { current_password: '', new_password: '' };
		form.message = { kind: 'success', text: 'Senha alterada' };
		return { form };
	},

	encerrar: async (event) => {
		const id = (await event.request.formData()).get('id');
		if (typeof id !== 'string') return fail(400, { sessionsError: UNAVAILABLE_MESSAGE });
		const result = await apiFor(event).DELETE('/v1/me/sessions/{id}', {
			params: { path: { id } }
		});
		// Já encerrada em outro lugar: a lista atualizada mostra isso.
		if (result.response.status === 404) return { sessionsMessage: 'Dispositivo desconectado' };
		return sessionsResult(event, result, 'Dispositivo desconectado');
	},

	'encerrar-outros': async (event) => {
		const result = await apiFor(event).DELETE('/v1/me/sessions');
		return sessionsResult(event, result, 'Outros dispositivos desconectados');
	}
};

function sessionsResult(
	event: RequestEvent,
	result: { response: Response; error?: unknown },
	sessionsMessage: string
) {
	if (result.response.ok) return { sessionsMessage };
	const { status, message } = readProblem(
		event,
		result.response,
		result.error as Problem | undefined
	);
	return fail(status, { sessionsError: message ?? UNAVAILABLE_MESSAGE });
}
