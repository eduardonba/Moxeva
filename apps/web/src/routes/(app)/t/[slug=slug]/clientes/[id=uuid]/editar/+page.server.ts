import { error, redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { FORBIDDEN_MESSAGE } from '#lib/config/messages.js';
import { describeCustomer, toCustomerForm } from '#lib/features/customers/customer.js';
import { customerSchema, toCustomerBody, type CustomerData } from '#lib/schemas/customer.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse, refuseStale } from '#lib/server/api/form.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const { tenant } = await event.parent();
	if (!tenant.permissions.includes('customers.write')) error(403, FORBIDDEN_MESSAGE);
	const result = await apiFor(event).GET('/v1/t/{slug}/customers/{id}', {
		params: { path: event.params }
	});
	if (!result.data) failLoad(event, result);
	const { id, name } = result.data;
	return {
		customer: { id, name },
		form: await superValidate<CustomerData, FormMessage>(
			toCustomerForm(result.data),
			zod4(customerSchema),
			{ errors: false }
		)
	};
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<CustomerData, FormMessage>(
			event.request,
			zod4(customerSchema)
		);
		if (!form.valid) return refuse(form);
		const api = apiFor(event);
		const params = { path: event.params };
		const result = await api.PUT('/v1/t/{slug}/customers/{id}', {
			params,
			body: { revision: form.data.revision, customer: toCustomerBody(form.data) }
		});
		if (result.error?.type === 'stale') {
			const current = await api.GET('/v1/t/{slug}/customers/{id}', { params });
			if (!current.data) return applyProblem(event, form, current);
			return refuseStale(form, toCustomerForm(current.data), describeCustomer);
		}
		if (!result.response.ok) return applyProblem(event, form, result);
		redirect(303, `/t/${event.params.slug}/clientes/${event.params.id}`);
	}
};
