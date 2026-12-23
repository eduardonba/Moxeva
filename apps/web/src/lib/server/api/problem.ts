import { error, redirect, type RequestEvent } from '@sveltejs/kit';
import type { components } from '#lib/api/schema.js';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';

export type Problem = components['schemas']['Problem'];

export interface FormProblem {
	/** Status HTTP da resposta do formulário. */
	status: number;
	/** Mensagens por campo, já em português. */
	fields: Record<string, string>;
	/** Mensagem geral, quando o problema não é de um campo. */
	message?: string;
}

function waitMessage(retryAfter: string | null): string {
	const seconds = Number(retryAfter);
	const minutes = Number.isFinite(seconds) && seconds > 0 ? Math.ceil(seconds / 60) : 1;
	return `Tentativas demais. Tente de novo em ${minutes} ${minutes === 1 ? 'minuto' : 'minutos'}.`;
}

/**
 * Traduz um erro da API para o que o formulário mostra. Sessão encerrada não volta: manda a
 * pessoa entrar e depois a devolve para a mesma página.
 */
export function readProblem(
	event: Pick<RequestEvent, 'url'>,
	response: Response,
	problem: Problem | undefined
): FormProblem {
	if (response.status === 401 && problem?.type === 'unauthenticated') {
		redirect(303, loginPath(event.url));
	}
	if (response.status === 422 && problem?.errors?.length) {
		return {
			status: 422,
			fields: Object.fromEntries(problem.errors.map(({ field, message }) => [field, message]))
		};
	}
	if (response.status === 429) {
		return { status: 429, fields: {}, message: waitMessage(response.headers.get('retry-after')) };
	}
	if (response.status === 401 && problem?.type === 'invalid-credentials') {
		return { status: 401, fields: {}, message: 'E-mail ou senha incorretos.' };
	}
	return { status: 503, fields: {}, message: UNAVAILABLE_MESSAGE };
}

/** Para funções `load`: sem os dados não há página para mostrar. */
export function failLoad(
	event: Pick<RequestEvent, 'url'>,
	result: { response: Response; error?: unknown }
): never {
	readProblem(event, result.response, result.error as Problem | undefined);
	error(503, UNAVAILABLE_MESSAGE);
}

/** Página de entrada que devolve a pessoa para onde ela estava. */
export function loginPath(url: URL): string {
	return `/entrar?${new URLSearchParams({ voltar: url.pathname + cleanSearch(url) })}`;
}

/** Sem o parâmetro da action (`?/salvar`), que não faz sentido repetir depois de entrar. */
function cleanSearch(url: URL): string {
	const params = new URLSearchParams(url.search);
	for (const name of [...params.keys()]) {
		if (name.startsWith('/')) params.delete(name);
	}
	const search = params.toString();
	return search && `?${search}`;
}
