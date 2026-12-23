import { isRedirect } from '@sveltejs/kit';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describe, expect, it } from 'vitest';
import { changePasswordSchema, completeSignupSchema, loginSchema } from '#lib/schemas/auth.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { applyProblem, refuse } from './form.js';

const event = { url: new URL('http://localhost:5173/conta/seguranca?/senha') };

function failure(status: number, error: unknown, headers: HeadersInit = {}) {
	return { response: new Response(null, { status, headers }), error };
}

const loginForm = () =>
	superValidate<{ email: string; password: string }, FormMessage>(
		{ email: 'ana@exemplo.com', password: 'uma frase bem longa' },
		zod4(loginSchema)
	);

describe('refuse', () => {
	it('apaga toda senha e mantém os outros campos', async () => {
		const form = await superValidate<
			{ current_password: string; new_password: string },
			FormMessage
		>(
			{ current_password: 'senha atual secreta', new_password: 'senha nova secreta' },
			zod4(changePasswordSchema)
		);
		const result = refuse(form);
		expect(result.status).toBe(422);
		expect(result.data.form.data).toEqual({ current_password: '', new_password: '' });
		expect(JSON.stringify(result.data)).not.toContain('secreta');

		const login = refuse(await loginForm(), 401);
		expect(login.status).toBe(401);
		expect(login.data.form.data).toEqual({ email: 'ana@exemplo.com', password: '' });
		expect(login.data.form.valid).toBe(false);
	});
});

describe('applyProblem', () => {
	it('põe o erro da API no campo de mesmo nome', async () => {
		const form = await superValidate<{ name: string; password: string }, FormMessage>(
			{ name: 'Ana', password: 'uma frase bem longa' },
			zod4(completeSignupSchema)
		);
		const result = applyProblem(
			event,
			form,
			failure(422, {
				type: 'validation',
				errors: [{ field: 'password', code: 'common', message: 'Escolha outra senha.' }]
			})
		);
		expect(result.status).toBe(422);
		expect(result.data.form.errors).toEqual({ password: ['Escolha outra senha.'] });
		expect(result.data.form.message).toBeUndefined();
	});

	it('erro de um campo que a tela não tem aparece no topo, sem se perder', async () => {
		const result = applyProblem(
			event,
			await loginForm(),
			failure(422, {
				type: 'validation',
				errors: [{ field: 'token', code: 'invalid', message: 'Link inválido.' }]
			})
		);
		expect(result.data.form.message).toEqual({ kind: 'error', text: 'Link inválido.' });
	});

	it('credenciais erradas não dizem qual campo está errado', async () => {
		const result = applyProblem(
			event,
			await loginForm(),
			failure(401, { type: 'invalid-credentials' })
		);
		expect(result.status).toBe(401);
		expect(result.data.form.errors).toEqual({});
		expect(result.data.form.message).toEqual({
			kind: 'error',
			text: 'E-mail ou senha incorretos.'
		});
	});

	it('link usado ou vencido troca a tela inteira', async () => {
		const result = applyProblem(event, await loginForm(), failure(404, { type: 'invalid-link' }));
		expect(result.status).toBe(404);
		expect(result.data.form.message).toEqual({ kind: 'invalid-link' });
	});

	it('limite de tentativas diz quanto esperar', async () => {
		const result = applyProblem(
			event,
			await loginForm(),
			failure(429, { type: 'rate-limited' }, { 'retry-after': '61' })
		);
		expect(result.status).toBe(429);
		expect(result.data.form.message).toEqual({
			kind: 'error',
			text: 'Tentativas demais. Tente de novo em 2 minutos.'
		});
	});

	it('sessão encerrada leva para a entrada e volta para a mesma página', async () => {
		const form = await loginForm();
		try {
			applyProblem(event, form, failure(401, { type: 'unauthenticated' }));
			expect.unreachable();
		} catch (thrown) {
			expect(isRedirect(thrown) && thrown.location).toBe('/entrar?voltar=%2Fconta%2Fseguranca');
		}
	});
});
