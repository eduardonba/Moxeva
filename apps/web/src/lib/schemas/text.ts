import { z } from './zod.js';

/** Conta caracteres como a API: um emoji vale 1, e não 2 como em `length`. */
export const chars = (value: string): number => [...value].length;

/** Nome de pessoa ou de empresa. A API usa as mesmas regras nos dois. */
export const nameField = (whenEmpty: string) =>
	z.string().check(
		z.trim(),
		z.minLength(1, whenEmpty),
		z.refine((value) => chars(value) <= 80, 'Use no máximo 80 caracteres.')
	);

export const EMAIL = /^[^\s@]+@[^\s@]+$/;

export const emailField = (whenEmpty: string) =>
	z
		.string()
		.check(
			z.trim(),
			z.minLength(1, whenEmpty),
			z.maxLength(254, 'Informe um e-mail válido.'),
			z.regex(EMAIL, 'Informe um e-mail válido.')
		);
