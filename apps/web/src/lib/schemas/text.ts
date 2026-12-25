import { STATES } from '#lib/config/states.js';
import { documentKind, normalizeDocument } from '#lib/utils/document.js';
import { parseMoneyInput } from '#lib/utils/money.js';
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

const EMAIL = /^[^\s@]+@[^\s@]+$/;

export const emailField = (whenEmpty: string) =>
	z
		.string()
		.check(
			z.trim(),
			z.minLength(1, whenEmpty),
			z.maxLength(254, 'Informe um e-mail válido.'),
			z.regex(EMAIL, 'Informe um e-mail válido.')
		);

const atMost = (max: number) =>
	z.refine<string>(
		(value) => chars(value) <= max,
		`Use no máximo ${max.toLocaleString('pt-BR')} caracteres.`
	);

/** O que não aparece na tela, como na API. Vem em texto colado, e a pessoa não teria como achar. */
const INVISIBLE =
	/[\u00AD\u115F\u1160\u200B\u200E\u200F\u202A-\u202E\u2060-\u206F\u3164\uFEFF\uFFA0\u{E0000}-\u{E007F}]/gu;

const onlyVisible = z.overwrite<string>((value) => value.replace(INVISIBLE, ''));

/** Em texto de uma linha, espaços repetidos valem um. */
const simpleSpaces = z.overwrite<string>((value) => value.trim().replace(/\s+/g, ' '));

/** Vazio passa; o resto precisa valer. */
const emptyOr = (valid: (value: string) => boolean, message: string) =>
	z.refine<string>((value) => value === '' || valid(value), message);

export const requiredText = (max: number, whenEmpty: string) =>
	z.string().check(simpleSpaces, z.minLength(1, whenEmpty), atMost(max));

export const optionalText = (max: number) =>
	z.string().check(onlyVisible, simpleSpaces, atMost(max));

/** Texto de várias linhas. O navegador manda cada quebra com dois caracteres; aqui ela vale um. */
export const longText = (max: number) =>
	z.string().check(
		onlyVisible,
		z.overwrite((value) => value.replace(/\r\n?|[\u2028\u2029]/g, '\n').trim()),
		atMost(max)
	);

export const optionalEmail = z.string().check(
	onlyVisible,
	z.trim(),
	z.toLowerCase(),
	emptyOr((value) => value.length <= 254 && EMAIL.test(value), 'Informe um e-mail válido.')
);

/** Fica como foi digitado, até com ramal. */
export const phoneField = z.string().check(
	onlyVisible,
	simpleSpaces,
	emptyOr(
		(value) => value.replace(/\D/g, '').length >= 8 && chars(value) <= 30,
		'Use pelo menos 8 números, e no máximo 30 caracteres.'
	)
);

/** CPF ou CNPJ, com ou sem pontuação. Vira só letras e números; se não sobra nada, fica o texto. */
export const documentField = z.string().check(
	z.overwrite((value) => normalizeDocument(value) || value.trim()),
	emptyOr(
		(value) => documentKind(value) !== undefined,
		'Confira o número. Ele não é um CPF nem um CNPJ.'
	)
);

export const postalCodeField = z.string().check(
	onlyVisible,
	z.overwrite((value) => value.replace(/[-.\s]/g, '')),
	emptyOr((value) => /^\d{8}$/.test(value), 'O CEP tem 8 números.')
);

export const stateField = z.string().check(
	z.trim(),
	z.toUpperCase(),
	emptyOr((value) => STATES.some((state) => state.value === value), 'Escolha um estado.')
);

/** Valor em reais. Sem JavaScript chega como foi digitado; vira o decimal que a API espera. */
export const moneyField = (whenEmpty: string) =>
	z.string().check(
		z.trim(),
		z.minLength(1, whenEmpty),
		z.overwrite((value) => parseMoneyInput(value) ?? value),
		emptyOr((value) => parseMoneyInput(value) === value, 'Digite um valor como 1.234,56.')
	);

/** Revisão do cadastro em que a edição se baseia. Num cadastro novo não há. */
export const revisionField = z._default(z.int(), 0);
