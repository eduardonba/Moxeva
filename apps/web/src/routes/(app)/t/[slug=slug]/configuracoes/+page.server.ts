import { error } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { FORBIDDEN_MESSAGE } from '#lib/config/messages.js';
import {
	profileSchema,
	toProfileBody,
	toProfileForm,
	type ProfileData
} from '#lib/schemas/profile.js';
import { tenantSchema } from '#lib/schemas/tenant.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

/** São dois formulários na página, e o identificador diz a qual a resposta pertence. */
const NAME = { id: 'nome' };
const PROFILE = { id: 'dados' };

export const load: PageServerLoad = async (event) => {
	const { tenant } = await event.parent();
	if (!tenant.permissions.includes('tenant.update')) error(403, FORBIDDEN_MESSAGE);
	const { slug } = event.params;
	const profile = await apiFor(event).GET('/v1/t/{slug}/profile', { params: { path: { slug } } });
	if (!profile.data) failLoad(event, profile);
	// A validação tira a pontuação do CNPJ e do CEP. Na tela, ela volta.
	const saved = toProfileForm(profile.data);
	const profileForm = await superValidate<ProfileData, FormMessage>(
		saved,
		zod4(profileSchema),
		PROFILE
	);
	profileForm.data = saved;
	return {
		nameForm: await superValidate<{ name: string }, FormMessage>(
			{ name: tenant.name },
			zod4(tenantSchema),
			NAME
		),
		profileForm
	};
};

export const actions: Actions = {
	nome: async (event) => {
		const form = await superValidate<{ name: string }, FormMessage>(
			event.request,
			zod4(tenantSchema),
			NAME
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).PATCH('/v1/t/{slug}', {
			params: { path: { slug: event.params.slug } },
			body: form.data
		});
		if (!result.response.ok) return applyProblem(event, form, result);
		form.message = { kind: 'success', text: 'Nome da empresa atualizado' };
		return { form };
	},
	dados: async (event) => {
		const form = await superValidate<ProfileData, FormMessage>(
			event.request,
			zod4(profileSchema),
			PROFILE
		);
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).PUT('/v1/t/{slug}/profile', {
			params: { path: { slug: event.params.slug } },
			body: toProfileBody(form.data)
		});
		if (!result.data) return applyProblem(event, form, result);
		form.data = toProfileForm(result.data);
		form.message = { kind: 'success', text: 'Dados da empresa atualizados' };
		return { form };
	}
};
