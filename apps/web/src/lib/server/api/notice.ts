import { fail, type RequestEvent } from '@sveltejs/kit';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { CONFIRMED } from '#lib/utils/action.js';
import type { Notice } from '#lib/utils/api-form.js';
import { isUuid } from '#lib/utils/uuid.js';
import { readProblem, type Problem } from './problem.js';

/** Resposta de uma ação sem campos. `place` diz em que parte da página ela aparece. */
export function notice<P extends string>(
	event: Pick<RequestEvent, 'url'>,
	result: { response: Response; error?: unknown },
	place: P,
	success: string
) {
	if (result.response.ok) {
		return { place, notice: { kind: 'success', text: success } satisfies Notice };
	}
	const problem = result.error as Problem | undefined;
	const { status, fields, message } = readProblem(event, result.response, problem);
	return refusal(place, status, message ?? Object.values(fields)[0]);
}

export const refusal = <P extends string>(place: P, status: number, text = UNAVAILABLE_MESSAGE) =>
	fail(status, { place, notice: { kind: 'error', text } satisfies Notice });

/** Antes de o JavaScript carregar, o botão envia direto, sem perguntar. A página pergunta então. */
export const isConfirmed = async (request: Request): Promise<boolean> =>
	hasConfirmed(await request.formData());

/** O mesmo, quando o formulário traz outros campos. */
export const hasConfirmed = (data: FormData): boolean =>
	data.get('confirmado') === CONFIRMED.confirmado;

/** Identificador enviado por um formulário. Vira parte do caminho da chamada à API. */
export function idFrom(data: FormData): string | undefined {
	const id = data.get('id');
	return typeof id === 'string' && isUuid(id) ? id : undefined;
}
