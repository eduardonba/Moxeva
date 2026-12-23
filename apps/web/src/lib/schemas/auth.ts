/**
 * Formulários de conta. Servem para responder rápido no navegador; quem decide é a API, que
 * valida tudo de novo e ainda recusa senhas comuns. Os nomes dos campos são os da API, para o
 * erro dela cair no campo certo.
 */
import { z } from './zod.js';

const MIN_PASSWORD_CHARS = 12;
const MAX_PASSWORD_CHARS = 128;

/** Conta caracteres como a API: um emoji vale 1, e não 2 como em `length`. */
const chars = (value: string) => [...value].length;

const email = z
	.string()
	.trim()
	.min(1, 'Informe seu e-mail.')
	.max(254, 'Informe um e-mail válido.')
	.regex(/^[^\s@]+@[^\s@]+$/, 'Informe um e-mail válido.');

const name = z
	.string()
	.trim()
	.min(1, 'Informe seu nome.')
	.refine((value) => chars(value) <= 80, 'Use no máximo 80 caracteres.');

const newPassword = z
	.string()
	.min(1, 'Informe sua senha.')
	.refine((value) => chars(value) >= MIN_PASSWORD_CHARS, 'Use pelo menos 12 caracteres.')
	.refine((value) => chars(value) <= MAX_PASSWORD_CHARS, 'Use no máximo 128 caracteres.');

const currentPassword = z.string().min(1, 'Informe sua senha.');

export const emailSchema = z.object({ email });
export const loginSchema = z.object({ email, password: currentPassword });
export const completeSignupSchema = z.object({ name, password: newPassword });
export const newPasswordSchema = z.object({ password: newPassword });
export const nameSchema = z.object({ name });
export const changePasswordSchema = z.object({
	current_password: currentPassword,
	new_password: newPassword
});
