import { error, redirect, type RequestEvent } from '@sveltejs/kit';
import { describeProblem, type FormProblem, type Problem } from '#lib/api/problem.js';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';

export type { FormProblem, Problem };

/**
 * Traduz um erro da API para o que o formulário mostra. Sessão encerrada não volta: manda a
 * pessoa entrar e depois a devolve para a mesma página. Vale também para a da administração.
 */
export function readProblem(
	event: Pick<RequestEvent, 'url'>,
	response: Response,
	problem: Problem | undefined
): FormProblem {
	if (response.status === 401 && problem?.type === 'unauthenticated') {
		redirect(303, loginPath(event.url));
	}
	if (response.status === 401 && problem?.type === 'admin-session-required') {
		redirect(303, adminLoginPath(event.url));
	}
	return describeProblem(response, problem);
}

/** Para funções `load`: sem os dados não há página para mostrar. */
export function failLoad(
	event: Pick<RequestEvent, 'url'>,
	result: { response: Response; error?: unknown }
): never {
	const problem = result.error as Problem | undefined;
	// A API responde o mesmo para o que não existe e para o que é de outra empresa.
	if (result.response.status === 404 && problem?.type === 'not-found') {
		// O texto do SvelteKit para um endereço que não existe. Ele vai escrito na página, e outro
		// deixaria separar a administração do Moxeva de um endereço inventado.
		error(404, 'Not Found');
	}
	const { status, message } = readProblem(event, result.response, problem);
	if (status === 403) error(403, message);
	error(503, UNAVAILABLE_MESSAGE);
}

/** Página de entrada que devolve a pessoa para onde ela estava. */
export function loginPath(url: URL): string {
	// Um arquivo não é lugar para voltar: ele baixaria, e a pessoa ficaria parada em "Entrar".
	const path = url.pathname.replace(/^(\/t\/[^/]+\/[^/]+\/[^/]+)\/pdf$/, '$1');
	return `/entrar?${new URLSearchParams({ voltar: path + cleanSearch(url) })}`;
}

/** O mesmo, na administração do Moxeva: a conta continua aberta, e falta só a senha. */
const adminLoginPath = (url: URL): string =>
	`/admin/entrar?${new URLSearchParams({ voltar: url.pathname + cleanSearch(url) })}`;

/** Sem o parâmetro da action (`?/salvar`), que não faz sentido repetir depois de entrar. */
function cleanSearch(url: URL): string {
	const params = new URLSearchParams(url.search);
	for (const name of [...params.keys()]) {
		if (name.startsWith('/')) params.delete(name);
	}
	const search = params.toString();
	return search && `?${search}`;
}
