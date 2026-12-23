import type { ActionFailure, RequestEvent } from '@sveltejs/kit';
import { fail, setError, type SuperValidated } from 'sveltekit-superforms';
import type { FormMessage } from '#lib/utils/api-form.js';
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
	return refuse(form, status);
}
