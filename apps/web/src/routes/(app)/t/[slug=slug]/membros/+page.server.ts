import { error } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { FORBIDDEN_MESSAGE } from '#lib/config/messages.js';
import { ROLES, type Role } from '#lib/features/tenants/roles.js';
import { inviteSchema, type Invite } from '#lib/schemas/invitation.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { idFrom, notice, refusal } from '#lib/server/api/notice.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

/** Um endereço digitado errado abre a primeira página, e um número alto demais, a última. */
const pageOf = (url: URL) => {
	const asked = url.searchParams.get('pagina') ?? '';
	return /^[1-9]\d{0,8}$/.test(asked) ? Number(asked) : 1;
};

export const load: PageServerLoad = async (event) => {
	const { tenant } = await event.parent();
	if (!tenant.permissions.includes('members.read')) error(403, FORBIDDEN_MESSAGE);
	const api = apiFor(event);
	const path = { slug: event.params.slug };
	const [members, invitations, form] = await Promise.all([
		api.GET('/v1/t/{slug}/members', { params: { path, query: { page: pageOf(event.url) } } }),
		api.GET('/v1/t/{slug}/invitations', { params: { path } }),
		superValidate<Invite, FormMessage>(zod4(inviteSchema))
	]);
	if (!members.data) failLoad(event, members);
	if (!invitations.data) failLoad(event, invitations);
	return {
		form,
		members: members.data,
		invitations: invitations.data,
		/** O mesmo instante no servidor e no navegador, para o texto não mudar ao carregar. */
		now: Date.now()
	};
};

const roleFrom = (data: FormData): Role | undefined =>
	ROLES.find((role) => role === data.get('role'));

export const actions: Actions = {
	convidar: async (event) => {
		const form = await superValidate<Invite, FormMessage>(event.request, zod4(inviteSchema));
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).POST('/v1/t/{slug}/invitations', {
			params: { path: { slug: event.params.slug } },
			body: form.data
		});
		if (!result.response.ok) return applyProblem(event, form, result);
		form.message = { kind: 'success', text: `Convite enviado para ${form.data.email}` };
		form.data.email = '';
		return { form };
	},
	reenviar: async (event) => {
		const id = idFrom(await event.request.formData());
		if (!id) return refusal('convites', 400);
		const result = await apiFor(event).POST('/v1/t/{slug}/invitations/{id}/resend', {
			params: { path: { slug: event.params.slug, id } }
		});
		const success = 'Convite reenviado. O link anterior deixou de funcionar.';
		return notice(event, result, 'convites', success);
	},
	cancelar: async (event) => {
		const id = idFrom(await event.request.formData());
		if (!id) return refusal('convites', 400);
		const result = await apiFor(event).DELETE('/v1/t/{slug}/invitations/{id}', {
			params: { path: { slug: event.params.slug, id } }
		});
		return notice(event, result, 'convites', 'Convite cancelado');
	},
	funcao: async (event) => {
		const data = await event.request.formData();
		const id = idFrom(data);
		const role = roleFrom(data);
		if (!id || !role) return refusal('pessoas', 400);
		const result = await apiFor(event).PATCH('/v1/t/{slug}/members/{id}', {
			params: { path: { slug: event.params.slug, id } },
			body: { role }
		});
		return notice(event, result, 'pessoas', 'Função alterada');
	},
	remover: async (event) => {
		const id = idFrom(await event.request.formData());
		if (!id) return refusal('pessoas', 400);
		const result = await apiFor(event).DELETE('/v1/t/{slug}/members/{id}', {
			params: { path: { slug: event.params.slug, id } }
		});
		return notice(event, result, 'pessoas', 'Pessoa removida');
	}
};
