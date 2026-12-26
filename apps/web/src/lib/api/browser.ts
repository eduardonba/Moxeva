/**
 * Chamadas à API feitas pelo navegador, por `/api` no próprio site (ADR-0001). Servem ao que muda
 * sem trocar de página, como buscas e o editor de orçamentos. O resto usa form actions.
 */
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { describeProblem, type Problem } from './problem.js';

export interface ApiFailure {
	ok: false;
	/**
	 * `signed-out`: a sessão acabou. `refused`: a API entendeu e recusou. `unavailable`: não deu
	 * para falar com ela, ou ela falhou, e tentar de novo pode funcionar.
	 */
	reason: 'signed-out' | 'refused' | 'unavailable';
	/** Zero quando não houve resposta. */
	status: number;
	problem?: Problem;
	/** Mensagens por campo, já em português. */
	fields: Record<string, string>;
	message: string;
}

export type ApiResult<T> = { ok: true; data: T } | ApiFailure;

const unavailable = (status = 0): ApiFailure => ({
	ok: false,
	reason: 'unavailable',
	status,
	fields: {},
	message: UNAVAILABLE_MESSAGE
});

async function readFailure(response: Response): Promise<ApiFailure> {
	const problem = (await response.json().catch(() => undefined)) as Problem | undefined;
	if (!problem?.type || response.status >= 500) return unavailable(response.status);
	const signedOut = response.status === 401 && problem.type === 'unauthenticated';
	const { fields, message = UNAVAILABLE_MESSAGE } = describeProblem(response, problem);
	return {
		ok: false,
		reason: signedOut ? 'signed-out' : 'refused',
		status: response.status,
		problem,
		fields,
		message
	};
}

/** Nunca lança erro, nem sem internet. `path` começa depois de `/v1`. */
export async function callApi<T>(
	path: string,
	{ method = 'GET', body, signal }: { method?: string; body?: unknown; signal?: AbortSignal } = {}
): Promise<ApiResult<T>> {
	try {
		const response = await fetch(`/api/v1${path}`, {
			method,
			signal,
			...(body === undefined
				? {}
				: { body: JSON.stringify(body), headers: { 'content-type': 'application/json' } })
		});
		if (!response.ok) return await readFailure(response);
		const data: unknown = response.status === 204 ? undefined : await response.json();
		return { ok: true, data: data as T };
	} catch {
		return unavailable();
	}
}
