import { redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { customerSchema, toCustomerBody, type CustomerData } from '#lib/schemas/customer.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { planNotice } from '#lib/server/api/plan.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { requirePermission } from '#lib/server/auth/require.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const { tenant } = await event.parent();
	requirePermission(tenant, 'customers.write');
	const [form, notice] = await Promise.all([
		superValidate<CustomerData, FormMessage>(zod4(customerSchema)),
		planNotice(event, 'customers')
	]);
	return { form, planNotice: notice };
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<CustomerData, FormMessage>(
			event.request,
			zod4(customerSchema)
		);
		if (!form.valid) return refuse(form);
		const { slug } = event.params;
		const result = await apiFor(event).POST('/v1/t/{slug}/customers', {
			params: { path: { slug } },
			body: toCustomerBody(form.data)
		});
		if (!result.data) return applyProblem(event, form, result);
		redirect(303, `/t/${slug}/clientes/${result.data.id}`);
	}
};
