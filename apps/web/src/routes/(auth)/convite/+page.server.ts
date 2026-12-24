import { error, fail, redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { completeSignupSchema } from '#lib/schemas/auth.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { failLoad, readProblem, type Problem } from '#lib/server/api/problem.js';
import { relaySessionCookie } from '#lib/server/auth/cookie.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

type Signup = { name: string; password: string };

const tokenOf = (url: URL) => url.searchParams.get('token') ?? '';
const typeOf = (cause: unknown) => (cause as Problem | undefined)?.type;

/** Abrir a página não gasta o link: leitores de e-mail costumam abrir links sozinhos. */
export const load: PageServerLoad = async (event) => {
	const { session } = event.locals;
	// Sem saber quem está conectado, a página poderia oferecer criar uma conta que já existe.
	if (session.kind === 'unavailable') error(503, UNAVAILABLE_MESSAGE);
	const result = await apiFor(event).POST('/v1/invitations/inspect', {
		body: { token: tokenOf(event.url) }
	});
	if (!result.data && typeOf(result.error) !== 'invalid-link') failLoad(event, result);
	const invitation = result.data ?? null;
	const email = session.kind === 'active' ? session.me.email : null;
	return {
		form: await superValidate<Signup, FormMessage>(zod4(completeSignupSchema)),
		invitation,
		account: email
			? {
					email,
					/** Só decide o que a tela mostra. Quem confere o e-mail ao aceitar é a API. */
					invited: email.toLowerCase() === invitation?.email.toLowerCase()
				}
			: null
	};
};

export const actions: Actions = {
	aceitar: async (event) => {
		const result = await apiFor(event).POST('/v1/invitations/accept', {
			body: { token: tokenOf(event.url) }
		});
		if (result.data) {
			relaySessionCookie(event.cookies, result.response);
			redirect(303, `/t/${result.data.slug}`);
		}
		if (typeOf(result.error) === 'invalid-link') return fail(404, { invalidLink: true });
		const problem = result.error as Problem | undefined;
		const { status, message } = readProblem(event, result.response, problem);
		return fail(status, { acceptError: message ?? UNAVAILABLE_MESSAGE });
	},
	'criar-conta': async (event) => {
		const form = await superValidate<Signup, FormMessage>(
			event.request,
			zod4(completeSignupSchema)
		);
		if (!form.valid) return refuse(form);
		const token = tokenOf(event.url);
		const result = await apiFor(event).POST('/v1/invitations/signup', {
			body: { token, ...form.data }
		});
		if (result.data) {
			relaySessionCookie(event.cookies, result.response);
			redirect(303, `/t/${result.data.slug}`);
		}
		// A conta surgiu depois que a página abriu. Aberta de novo, ela pede para entrar.
		if (typeOf(result.error) === 'account-exists') {
			redirect(303, `/convite?token=${encodeURIComponent(token)}`);
		}
		return applyProblem(event, form, result);
	}
};
