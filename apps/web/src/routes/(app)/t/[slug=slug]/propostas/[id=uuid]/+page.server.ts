import { fail, redirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describeProposal, toProposalForm } from '#lib/features/proposals/proposal.js';
import type { AnswerFields } from '#lib/features/proposals/questions.js';
import { proposalSchema, toProposalBody, type ProposalData } from '#lib/schemas/proposal.js';
import { apiFor } from '#lib/server/api/client.js';
import { applyProblem, refuse, refuseStale } from '#lib/server/api/form.js';
import { hasConfirmed, idFrom, isConfirmed, notice, refusal } from '#lib/server/api/notice.js';
import { planNotice } from '#lib/server/api/plan.js';
import { failLoad, readProblem } from '#lib/server/api/problem.js';
import { openDraft } from '#lib/server/api/proposals.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import type { Actions, PageServerLoad, PageServerLoadEvent } from './$types';

const STALE_MESSAGE =
	'O orçamento ou a proposta mudou depois que você abriu esta página. Confira de novo antes de gerar o link.';

/** As situações em que o link abre alguma coisa. */
const WITH_LINK = ['sent', 'viewed', 'approved', 'rejected'];
/** As situações em que cabe outra versão. */
const REOPENABLE = ['rejected', 'expired', 'canceled'];

export const load: PageServerLoad = async (event) => {
	const [{ tenant }, result] = await Promise.all([
		event.parent(),
		apiFor(event).GET('/v1/t/{slug}/proposals/{id}', { params: { path: event.params } })
	]);
	if (!result.data) failLoad(event, result);
	const proposal = result.data;
	/** O link é segredo, e o resto muda a proposta: nada disto chega a quem só lê. */
	const canWrite = tenant.permissions.includes('proposals.write');
	const [form, link, next, limit] = await Promise.all([
		canWrite && proposal.state === 'draft'
			? superValidate<ProposalData, FormMessage>(toProposalForm(proposal), zod4(proposalSchema), {
					errors: false
				})
			: undefined,
		canWrite && WITH_LINK.includes(proposal.state) ? readLink(event) : undefined,
		canWrite && REOPENABLE.includes(proposal.state)
			? nextVersion(event, proposal.budget_id)
			: undefined,
		// As outras versões não gastam o limite do mês.
		canWrite && proposal.state === 'draft' && proposal.version === 1
			? planNotice(event, 'proposals')
			: undefined
	]);
	return { proposal, form, link, next, planNotice: limit };
};

async function readLink(
	event: PageServerLoadEvent
): Promise<{ url?: string; message?: string } | undefined> {
	const result = await apiFor(event).GET('/v1/t/{slug}/proposals/{id}/link', {
		params: { path: event.params }
	});
	if (result.data) return { url: result.data.url };
	// Cancelada entre um pedido e outro.
	if (result.error.type === 'proposal-closed') return undefined;
	return { message: readProblem(event, result.response, result.error).message };
}

/** O rascunho que já existe, ou `null` se dá para criar um. Sem valor, não cabe outra versão. */
async function nextVersion(
	event: PageServerLoadEvent,
	id: string
): Promise<{ draft: string | null } | undefined> {
	const result = await apiFor(event).GET('/v1/t/{slug}/budgets/{id}', {
		params: { path: { slug: event.params.slug, id } }
	});
	if (!result.data) failLoad(event, result);
	if (result.data.state === 'approved') return undefined;
	return { draft: result.data.proposals.find(({ state }) => state === 'draft')?.id ?? null };
}

/** Por que o link não foi gerado, e onde resolver. */
interface Refused {
	text: string;
	/** O que há de errado com a validade. */
	date?: string;
	/** Se falta algo nos itens, que são do orçamento. */
	items?: boolean;
	/** A versão que já foi aprovada. */
	approved?: string;
}
const refuseSending = (status: number, refused: Refused) =>
	fail(status, { place: 'envio' as const, refused });

const revisionFrom = (data: FormData, name: string): number | undefined => {
	const typed = data.get(name);
	return typeof typed === 'string' && /^\d{1,9}$/.test(typed) ? Number(typed) : undefined;
};

const asking = <A extends string>(confirming: A, typed?: AnswerFields) => ({
	place: 'proposta' as const,
	confirming,
	typed
});

export const actions: Actions = {
	salvar: async (event) => {
		const form = await superValidate<ProposalData, FormMessage>(
			event.request,
			zod4(proposalSchema)
		);
		if (!form.valid) return refuse(form);
		const api = apiFor(event);
		const params = { path: event.params };
		const result = await api.PUT('/v1/t/{slug}/proposals/{id}', {
			params,
			body: toProposalBody(form.data)
		});
		if (result.error?.type === 'stale') {
			const current = await api.GET('/v1/t/{slug}/proposals/{id}', { params });
			if (!current.data) return applyProblem(event, form, current);
			return refuseStale(form, toProposalForm(current.data), describeProposal);
		}
		if (!result.data) return applyProblem(event, form, result);
		form.data = toProposalForm(result.data);
		form.message = { kind: 'success', text: 'Rascunho salvo' };
		return { form };
	},

	enviar: async (event) => {
		const data = await event.request.formData();
		const revision = revisionFrom(data, 'revision');
		const budgetRevision = revisionFrom(data, 'budget_revision');
		if (!hasConfirmed(data)) {
			// A pergunta confirma o que a pessoa conferiu, e não o que a página acabou de carregar.
			const seen = { revision: `${revision ?? ''}`, budget_revision: `${budgetRevision ?? ''}` };
			return { ...asking('enviar'), seen };
		}
		if (revision === undefined || budgetRevision === undefined) {
			return refuseSending(409, { text: STALE_MESSAGE });
		}
		const api = apiFor(event);
		const result = await api.POST('/v1/t/{slug}/proposals/{id}/send', {
			params: { path: event.params },
			body: { revision, budget_revision: budgetRevision }
		});
		// O endereço não vai na resposta: a página o pede ao carregar de novo, e só para quem pode.
		if (result.data) {
			return notice(event, result, 'link', 'Link gerado. Copie e mande para o cliente.');
		}
		if (result.error.type === 'stale') return refuseSending(409, { text: STALE_MESSAGE });
		const approved =
			result.error.type === 'already-approved' ? await findApproved(event) : undefined;
		if (approved) {
			return refuseSending(409, {
				text: `A versão ${approved.version} acabou de ser aprovada. Não dá para enviar outra.`,
				approved: approved.id
			});
		}
		const { status, fields, message } = readProblem(event, result.response, result.error);
		return refuseSending(status, {
			text: message ?? Object.values(fields).join(' '),
			...(fields.items && { items: true }),
			...(fields.valid_until && { date: fields.valid_until })
		});
	},

	excluir: async (event) => {
		if (!(await isConfirmed(event.request))) return asking('excluir');
		const result = await apiFor(event).DELETE('/v1/t/{slug}/proposals/{id}', {
			params: { path: event.params }
		});
		if (!result.response.ok) return notice(event, result, 'proposta', '');
		redirect(303, `/t/${event.params.slug}/propostas?excluido=1`);
	},

	'trocar-link': async (event) => {
		if (!(await isConfirmed(event.request))) return asking('trocar-link');
		const result = await apiFor(event).POST('/v1/t/{slug}/proposals/{id}/link', {
			params: { path: event.params }
		});
		return notice(event, result, 'link', 'Link trocado. Mande o novo ao cliente.');
	},

	cancelar: async (event) => {
		if (!(await isConfirmed(event.request))) return asking('cancelar');
		const result = await apiFor(event).POST('/v1/t/{slug}/proposals/{id}/cancel', {
			params: { path: event.params }
		});
		return notice(event, result, 'proposta', 'Proposta cancelada');
	},

	responder: async (event) => {
		const data = await event.request.formData();
		const decision = data.get('decision');
		const typed = data.get('note');
		const note = typeof typed === 'string' ? typed : '';
		if (decision !== 'approved' && decision !== 'rejected') return refusal('proposta', 400);
		if (!hasConfirmed(data)) return asking('responder', { decision, note });
		const result = await apiFor(event).POST('/v1/t/{slug}/proposals/{id}/answer', {
			params: { path: event.params },
			body: { decision, note: note.trim() || null }
		});
		return notice(event, result, 'proposta', 'Resposta registrada');
	},

	'nova-versao': async (event) => {
		const id = idFrom(await event.request.formData());
		if (!id) return refusal('proposta', 400);
		return openDraft(event, { slug: event.params.slug, id }, 'proposta');
	}
};

/** Qual versão do mesmo orçamento foi aprovada. */
async function findApproved(event: Parameters<Actions[string]>[0]) {
	const api = apiFor(event);
	const { slug, id } = event.params;
	const proposal = await api.GET('/v1/t/{slug}/proposals/{id}', {
		params: { path: { slug, id } }
	});
	if (!proposal.data) return undefined;
	const budget = await api.GET('/v1/t/{slug}/budgets/{id}', {
		params: { path: { slug, id: proposal.data.budget_id } }
	});
	return budget.data?.proposals.find(({ state }) => state === 'approved');
}
