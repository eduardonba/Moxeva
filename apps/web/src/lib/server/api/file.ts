import { error, type RequestEvent } from '@sveltejs/kit';
import { readProblem, type Problem } from './problem.js';

/** Só o que o navegador precisa para mostrar ou guardar o arquivo. */
const KEPT_HEADERS = ['content-type', 'content-disposition'] as const;

/** Recusas que só existem aqui, ou que aqui querem dizer outra coisa. */
const MESSAGES: Partial<Record<string, { status: number; message: string }>> = {
	'invalid-link': {
		status: 404,
		message: 'Este link não vale mais. Peça um novo para quem enviou a proposta.'
	},
	busy: {
		status: 503,
		message: 'Muitos PDFs sendo gerados agora. Tente de novo em instantes.'
	}
};

/**
 * Entrega um arquivo que a API devolveu, pedido com `parseAs: 'stream'`. Uma recusa vira uma página
 * com o motivo (`src/error.html`), e não um JSON nem um arquivo quebrado.
 */
export function deliver(
	event: Pick<RequestEvent, 'url'>,
	result: { response: Response; data?: ReadableStream | null; error?: unknown }
): Response {
	const { response } = result;
	if (!response.ok) {
		const problem = result.error as Problem | undefined;
		const { status, message } =
			MESSAGES[problem?.type ?? ''] ?? readProblem(event, response, problem);
		error(status, message);
	}
	const headers = new Headers({ 'cache-control': 'private, no-store' });
	for (const name of KEPT_HEADERS) {
		const value = response.headers.get(name);
		if (value !== null) headers.set(name, value);
	}
	return new Response(result.data, { headers });
}
