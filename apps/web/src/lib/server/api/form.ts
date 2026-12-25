import type { ActionFailure, RequestEvent } from '@sveltejs/kit';
import { fail, setError, type SuperValidated } from 'sveltekit-superforms';
import type { DescribedField, FormMessage } from '#lib/utils/api-form.js';
import { readProblem, type Problem } from './problem.js';

type Fields = Record<string, unknown>;
type Form<T extends Fields> = SuperValidated<T, FormMessage>;

/** Devolve o formulário com os erros. Senha nunca volta para o navegador. */
export function refuse<T extends Fields>(form: Form<T>, status = 422): Failure<T> {
	const data: Fields = form.data;
	for (const name of Object.keys(data)) {
		if (name.includes('password')) data[name] = '';
	}
	form.valid = false;
	return fail(status, { form });
}

type Failure<T extends Fields> = ActionFailure<{ form: Form<T> }>;

/** Passa um erro da API para o formulário: no campo, quando houver um, ou no topo. */
export function applyProblem<T extends Fields>(
	event: Pick<RequestEvent, 'url'>,
	form: Form<T>,
	result: { response: Response; error?: unknown }
): Failure<T> {
	const problem = result.error as Problem | undefined;
	if (problem?.type === 'invalid-link') {
		form.message = { kind: 'invalid-link' };
		return refuse(form, 404);
	}
	const { status, fields, message } = readProblem(event, result.response, problem);
	let general = message;
	for (const [field, text] of Object.entries(fields)) {
		if (field in form.data) setError(form as SuperValidated<Fields>, field, text);
		else general ??= text;
	}
	if (general) form.message = { kind: 'error', text: general };
	if (problem?.type === 'duplicate') {
		form.message = { kind: 'duplicate', existing: problem.existing ?? null };
	}
	return refuse(form, status);
}

/**
 * Recusa de uma edição porque alguém salvou antes. Mantém o que foi digitado, diz o que está salvo
 * de diferente e passa a valer a revisão nova: salvar de novo substitui.
 */
export function refuseStale<T extends Fields & { revision: number }>(
	form: Form<T>,
	saved: T,
	/** Os campos como a pessoa os lê, sempre os mesmos e na mesma ordem. */
	describe: (data: T) => DescribedField[]
): Failure<T> {
	const typed = describe(form.data);
	const changes = describe(saved).filter(({ value }, index) => value !== typed[index]?.value);
	form.message = { kind: 'stale', changes };
	form.data.revision = saved.revision;
	return refuse(form, 409);
}
