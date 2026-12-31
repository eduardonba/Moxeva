import { redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { adminPasswordSchema } from '#lib/schemas/admin.js';
import { adminApiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { failLoad } from '#lib/server/api/problem.js';
import { requireAdministrator } from '#lib/server/auth/admin.js';
import { relayAdminCookie } from '#lib/server/auth/cookie.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { safeRedirect } from '#lib/utils/redirect.js';
import type { Actions, PageServerLoad } from './$types';

type Password = { password: string };

const HOME = '/admin';
const next = (url: URL) => safeRedirect(url.searchParams.get('voltar'), HOME);

export const load: PageServerLoad = async ({ parent, url }) => {
	const { admin } = await parent();
	if (admin.open) redirect(303, next(url));
	return { form: await superValidate<Password, FormMessage>(zod4(adminPasswordSchema)) };
};

export const actions: Actions = {
	entrar: async (event) => {
		await requireAdministrator(event);
		const form = await superValidate<Password, FormMessage>(
			event.request,
			zod4(adminPasswordSchema)
		);
		if (!form.valid) return refuse(form);
		const result = await adminApiFor(event).POST('/v1/admin/session', { body: form.data });
		if (result.error?.type === 'invalid-credentials') {
			form.message = { kind: 'error', text: 'Senha incorreta.' };
			return refuse(form, 401);
		}
		if (!result.response.ok) return applyProblem(event, form, result);
		relayAdminCookie(event.cookies, result.response);
		redirect(303, next(event.url));
	},
	sair: async (event) => {
		await requireAdministrator(event);
		const result = await adminApiFor(event).DELETE('/v1/admin/session');
		if (!result.response.ok) failLoad(event, result);
		relayAdminCookie(event.cookies, result.response);
		redirect(303, '/admin/entrar');
	}
};
