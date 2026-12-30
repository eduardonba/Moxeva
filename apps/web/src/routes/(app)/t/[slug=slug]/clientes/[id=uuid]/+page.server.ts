import { redirect } from '@sveltejs/kit';
import { superValidate, type SuperValidated } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { toContactForm } from '#lib/features/customers/customer.js';
import { contactSchema, toContactBody, type ContactData } from '#lib/schemas/customer.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse } from '#lib/server/api/form.js';
import { idFrom, isConfirmed, notice, refusal } from '#lib/server/api/notice.js';
import { planNotice } from '#lib/server/api/plan.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { FormMessage, Notice } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad } from './$types';

/** Cada contato tem o próprio formulário, e o identificador dele diz a qual o erro pertence. */
const NEW_CONTACT = 'novo-contato';

export const load: PageServerLoad = async (event) => {
	const api = apiFor(event);
	const { slug, id } = event.params;
	const [{ tenant }, result, budgets] = await Promise.all([
		event.parent(),
		api.GET('/v1/t/{slug}/customers/{id}', { params: { path: { slug, id } } }),
		api.GET('/v1/t/{slug}/budgets', { params: { path: { slug }, query: { customer: id } } })
	]);
	if (!result.data) failLoad(event, result);
	if (!budgets.data) failLoad(event, budgets);
	const canWrite = tenant.permissions.includes('customers.write');
	const editable = canWrite ? result.data.contacts : [];
	return {
		customer: result.data,
		/** Os mais novos, sem os arquivados. */
		budgets: budgets.data,
		/** Só desarquivar ocupa um lugar no plano. */
		planNotice: canWrite && result.data.archived ? await planNotice(event, 'customers') : undefined,
		contactForms: await Promise.all(
			editable.map((contact) =>
				superValidate<ContactData, FormMessage>(toContactForm(contact), zod4(contactSchema), {
					id: contact.id,
					errors: false
				})
			)
		),
		newContact: await superValidate<ContactData, FormMessage>(zod4(contactSchema), {
			id: NEW_CONTACT
		})
	};
};

/** Com JavaScript a confirmação vem do formulário; sem ele, da página, com o formulário fechado. */
function saved(form: SuperValidated<ContactData, FormMessage>, text: string) {
	const success = { kind: 'success', text } satisfies Notice;
	form.message = success;
	return { form, place: 'contatos' as const, notice: success };
}

export const actions: Actions = {
	arquivar: async (event) => {
		const result = await apiFor(event).POST('/v1/t/{slug}/customers/{id}/archive', {
			params: { path: event.params }
		});
		return notice(event, result, 'cliente', 'Cliente arquivado');
	},
	desarquivar: async (event) => {
		const result = await apiFor(event).POST('/v1/t/{slug}/customers/{id}/restore', {
			params: { path: event.params }
		});
		return notice(event, result, 'cliente', 'Cliente desarquivado');
	},
	excluir: async (event) => {
		if (!(await isConfirmed(event.request))) {
			return { place: 'cliente' as const, confirming: true };
		}
		const result = await apiFor(event).DELETE('/v1/t/{slug}/customers/{id}', {
			params: { path: event.params }
		});
		if (!result.response.ok) return notice(event, result, 'cliente', '');
		redirect(303, `/t/${event.params.slug}/clientes?excluido=1`);
	},
	contato: async (event) => {
		const form = await superValidate<ContactData, FormMessage>(event.request, zod4(contactSchema), {
			id: NEW_CONTACT
		});
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).POST('/v1/t/{slug}/customers/{id}/contacts', {
			params: { path: event.params },
			body: toContactBody(form.data)
		});
		if (!result.response.ok) return applyProblem(event, form, result);
		form.data = { name: '', role: '', email: '', phone: '' };
		return saved(form, 'Contato adicionado');
	},
	'editar-contato': async (event) => {
		const data = await event.request.formData();
		const contactId = idFrom(data);
		if (!contactId) return refusal('contatos', 400);
		const form = await superValidate<ContactData, FormMessage>(data, zod4(contactSchema), {
			id: contactId
		});
		if (!form.valid) return refuse(form);
		const result = await apiFor(event).PUT('/v1/t/{slug}/customers/{id}/contacts/{contact_id}', {
			params: { path: { ...event.params, contact_id: contactId } },
			body: toContactBody(form.data)
		});
		if (!result.response.ok) return applyProblem(event, form, result);
		return saved(form, 'Contato salvo');
	},
	'remover-contato': async (event) => {
		const contactId = idFrom(await event.request.formData());
		if (!contactId) return refusal('contatos', 400);
		const result = await apiFor(event).DELETE('/v1/t/{slug}/customers/{id}/contacts/{contact_id}', {
			params: { path: { ...event.params, contact_id: contactId } }
		});
		return notice(event, result, 'contatos', 'Contato removido');
	}
};
