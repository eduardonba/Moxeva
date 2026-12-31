import { error } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { suspensionSchema, type SuspensionData } from '#lib/schemas/suspension.js';
import { adminApiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { notice, refusal } from '#lib/server/api/notice.js';
import { failLoad } from '#lib/server/api/problem.js';
import { requireAdministrator } from '#lib/server/auth/admin.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

/** A API registra cada abertura desta página. */
export const load: PageServerLoad = async (event) => {
	const { slug } = event.params;
	const api = adminApiFor(event);
	const [plans, tenant] = await Promise.all([
		api.GET('/v1/plans'),
		api.GET('/v1/admin/tenants/{slug}', { params: { path: { slug } } })
	]);
	if (!tenant.data) failLoad(event, tenant);
	if (!plans.data) failLoad(event, plans);
	return {
		tenant: tenant.data,
		plans: plans.data,
		suspensionForm: await superValidate<SuspensionData, FormMessage>(
			{ reason: tenant.data.suspension?.reason ?? '', address: '' },
			zod4(suspensionSchema(slug)),
			{ errors: false }
		)
	};
};

export const actions: Actions = {
	plano: async (event) => {
		await requireAdministrator(event);
		const plan = (await event.request.formData()).get('plan');
		if (typeof plan !== 'string') return refusal('plano', 400);
		const result = await adminApiFor(event).PUT('/v1/admin/tenants/{slug}/plan', {
			params: { path: { slug: event.params.slug } },
			body: { plan }
		});
		const name = result.data?.plan.name;
		return notice(event, result, 'plano', `A empresa está no plano ${name}.`);
	},
	suspender: async (event) => {
		await requireAdministrator(event);
		const { slug } = event.params;
		const form = await superValidate<SuspensionData, FormMessage>(
			event.request,
			zod4(suspensionSchema(slug))
		);
		const { reason } = form.data;
		if (!form.valid || !reason) return refuse(form);
		const result = await adminApiFor(event).PUT('/v1/admin/tenants/{slug}/suspension', {
			params: { path: { slug } },
			body: { reason }
		});
		if (result.response.status === 404) error(404, 'Página não encontrada');
		if (!result.response.ok) return applyProblem(event, form, result);
		form.data.address = '';
		form.message = { kind: 'success', text: 'Suspensão salva' };
		return { form };
	},
	reativar: async (event) => {
		await requireAdministrator(event);
		const result = await adminApiFor(event).DELETE('/v1/admin/tenants/{slug}/suspension', {
			params: { path: { slug: event.params.slug } }
		});
		return notice(event, result, 'suspensao', 'Empresa reativada');
	}
};
