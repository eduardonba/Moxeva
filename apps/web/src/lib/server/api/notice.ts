import { fail, type RequestEvent } from '@sveltejs/kit';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import type { Notice } from '#lib/utils/api-form.js';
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

const ID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;

/** Identificador enviado por um formulário. Vira parte do caminho da chamada à API. */
export function idFrom(data: FormData): string | undefined {
	const id = data.get('id');
	return typeof id === 'string' && ID.test(id) ? id : undefined;
}
