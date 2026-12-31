import { error } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { FORBIDDEN_MESSAGE } from '#lib/config/messages.js';
import { ROLES, type Role } from '#lib/features/tenants/roles.js';
import { inviteSchema, type Invite } from '#lib/schemas/invitation.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { idFrom, notice, refusal } from '#lib/server/api/notice.js';
import { planNotice } from '#lib/server/api/plan.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { pageFrom } from '#lib/utils/pagination.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const { tenant } = await event.parent();
	if (!tenant.permissions.includes('members.read')) error(403, FORBIDDEN_MESSAGE);
	const api = apiFor(event);
	const path = { slug: event.params.slug };
	const canInvite = tenant.permissions.includes('members.manage');
	const [members, invitations, form, limit] = await Promise.all([
		api.GET('/v1/t/{slug}/members', {
			params: { path, query: { page: pageFrom(event.url.searchParams) } }
		}),
		api.GET('/v1/t/{slug}/invitations', { params: { path } }),
		superValidate<Invite, FormMessage>(zod4(inviteSchema)),
		canInvite ? planNotice(event, 'members') : undefined
	]);
	if (!members.data) failLoad(event, members);
	if (!invitations.data) failLoad(event, invitations);
	// A API diz quem a pessoa poderia gerenciar. Com a empresa suspensa, ninguém.
	const readable = <T extends { manageable: boolean }>(items: T[]): T[] =>
		tenant.suspension ? items.map((item) => ({ ...item, manageable: false })) : items;
	return {
		form,
		planNotice: limit,
		members: { ...members.data, items: readable(members.data.items) },
		invitations: readable(invitations.data),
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
