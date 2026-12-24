import { error, redirect, type RequestEvent } from '@sveltejs/kit';
import type { components } from '#lib/api/schema.js';
import { FORBIDDEN_MESSAGE, NOT_FOUND_MESSAGE, UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';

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

/** O que a pessoa lê em cada recusa. Uma resposta que não está aqui é defeito, e não uma recusa. */
const KNOWN = new Map([
	['invalid-credentials', { status: 401, message: 'E-mail ou senha incorretos.' }],
	['forbidden', { status: 403, message: FORBIDDEN_MESSAGE }],
	['not-found', { status: 404, message: NOT_FOUND_MESSAGE }],
	[
		'tenant-limit',
		{ status: 409, message: 'Você já é Dono de 5 empresas, o máximo por enquanto.' }
	],
	// Só acontece com quem sai: para mudar ou remover um Dono é preciso ser outro.
	[
		'last-owner',
		{ status: 409, message: 'Você é o único Dono. Torne outra pessoa Dono antes de sair.' }
	],
	[
		'invitation-limit',
		{
			status: 409,
			message: 'Já há 50 convites em aberto. Cancele algum antes de enviar outro.'
		}
	],
	['invitation-other-email', { status: 409, message: 'Este convite é para outro e-mail.' }]
]);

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
	const known = KNOWN.get(problem?.type ?? '');
	if (known && known.status === response.status) return { fields: {}, ...known };
	return { status: 503, fields: {}, message: UNAVAILABLE_MESSAGE };
}

/** Para funções `load`: sem os dados não há página para mostrar. */
export function failLoad(
	event: Pick<RequestEvent, 'url'>,
	result: { response: Response; error?: unknown }
): never {
	const problem = result.error as Problem | undefined;
	// A API responde o mesmo para o que não existe e para o que é de outra empresa.
	if (result.response.status === 404 && problem?.type === 'not-found') {
		error(404, 'Página não encontrada');
	}
	const { status, message } = readProblem(event, result.response, problem);
	if (status === 403) error(403, message);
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
