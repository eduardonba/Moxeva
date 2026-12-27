import { error, fail, redirect } from '@sveltejs/kit';
import { describeProblem } from '#lib/api/problem.js';
import type { components } from '#lib/api/schema.js';
import { UNCONFIRMED, type AnswerRefusal } from '#lib/features/proposals/client.js';
import { apiFor } from '#lib/server/api/client.js';
import type { Actions, PageServerLoad, RequestEvent } from './$types';

/** O formato do token não é conferido aqui: um malformado recebe o mesmo que um inventado. */
export const load: PageServerLoad = async (event) => {
	const result = await apiFor(event).POST('/v1/public/proposals/open', {
		body: { token: event.params.token }
	});
	if (result.data) return { proposal: result.data };
	const { status, message } = describeProblem(result.response, result.error);
	if (result.error.type === 'invalid-link') {
		error(404, 'Peça um novo para quem enviou a proposta.');
	}
	if (status === 429 && message) error(429, message);
	error(503, 'Não foi possível abrir a proposta agora. Tente de novo em alguns instantes.');
};

const textOf = (data: FormData, name: string): string => {
	const value = data.get(name);
	return typeof value === 'string' ? value : '';
};

async function answer(event: RequestEvent, decision: components['schemas']['Decision']) {
	const data = await event.request.formData();
	const typed = { name: textOf(data, 'name'), note: textOf(data, 'note') };
	/** O formulário diz se houve um envio antes deste que ficou sem retorno. */
	const retry = data.has('retry');
	const refuse = (status: number, why: Partial<AnswerRefusal>) =>
		fail<AnswerRefusal>(status, { ...typed, ...(retry && { unconfirmed: true }), ...why });
	const result = await apiFor(event).POST('/v1/public/proposals/answer', {
		body: {
			token: event.params.token,
			decision,
			name: typed.name,
			note: decision === 'rejected' ? typed.note.trim() || null : null
		}
	});
	const type = result.error?.type;
	// Já respondida pode ter sido o primeiro toque desta pessoa, com a internet falhando na volta. A
	// página mostra a resposta que valeu, e recarregar não envia de novo.
	if (result.data || type === 'already-answered') {
		redirect(303, `/p/${encodeURIComponent(event.params.token)}`);
	}
	if (type === 'invalid-link') {
		error(
			404,
			retry
				? 'Não foi possível confirmar se a sua resposta foi registrada. Fale com quem enviou a proposta.'
				: 'Sua resposta não foi registrada. Peça um link novo para quem enviou a proposta.'
		);
	}
	// A página carrega de novo e já mostra que venceu, ou que quem abriu é da empresa.
	if (type === 'proposal-expired') return refuse(409, { late: true });
	if (type === 'member-view') return refuse(403, {});
	const { status, fields, message } = describeProblem(result.response, result.error);
	if (status >= 500) return refuse(status, { message: UNCONFIRMED, unconfirmed: true });
	if (message) return refuse(status, { message });
	return refuse(status, { errors: fields });
}

export const actions: Actions = {
	aprovar: (event) => answer(event, 'approved'),
	recusar: (event) => answer(event, 'rejected')
};
