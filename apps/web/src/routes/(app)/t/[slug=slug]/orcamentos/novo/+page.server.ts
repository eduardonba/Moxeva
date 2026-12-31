import { error, redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { FORBIDDEN_MESSAGE } from '#lib/config/messages.js';
import { newBudgetSchema, type NewBudgetData } from '#lib/schemas/budget.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { planNotice } from '#lib/server/api/plan.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { isUuid } from '#lib/utils/uuid.js';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const { tenant } = await event.parent();
	if (!tenant.permissions.includes('budgets.write')) error(403, FORBIDDEN_MESSAGE);
	const id = event.url.searchParams.get('cliente') ?? '';
	const [found, limit] = await Promise.all([
		isUuid(id)
			? apiFor(event).GET('/v1/t/{slug}/customers/{id}', {
					params: { path: { slug: event.params.slug, id } }
				})
			: undefined,
		// Quem ainda não é cliente é cadastrado nesta mesma tela.
		tenant.permissions.includes('customers.write') ? planNotice(event, 'customers') : undefined
	]);
	// Um cliente que acabou de ser excluído não impede de começar com outro.
	if (found && !found.data && found.response.status !== 404) failLoad(event, found);
	const customer = found?.data?.archived ? undefined : found?.data;
	return {
		form: await superValidate<NewBudgetData, FormMessage>(
			{ customer_id: customer?.id ?? '' },
			zod4(newBudgetSchema),
			{ errors: false }
		),
		planNotice: limit,
		customer: customer && { id: customer.id, name: customer.name },
		/** Por que o cliente do endereço não veio escolhido. */
		unusable: found?.data?.archived
			? `${found.data.name} está arquivado. Escolha outro cliente ou desarquive-o antes.`
			: undefined
	};
};

export const actions: Actions = {
	default: async (event) => {
		const form = await superValidate<NewBudgetData, FormMessage>(
			event.request,
			zod4(newBudgetSchema)
		);
		if (!form.valid) return refuse(form);
		const { slug } = event.params;
		const result = await apiFor(event).POST('/v1/t/{slug}/budgets', {
			params: { path: { slug } },
			body: form.data
		});
		if (!result.data) return applyProblem(event, form, result);
		redirect(303, `/t/${slug}/orcamentos/${result.data.id}`);
	}
};
