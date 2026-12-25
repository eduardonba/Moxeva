/** CPF e CNPJ. As mesmas regras da API, para avisar antes de enviar. */

export type DocumentKind = 'cpf' | 'cnpj';

const CPF = /^\d{11}$/;
/** As 12 primeiras posições podem ter letras. */
const CNPJ = /^[0-9A-Z]{12}\d{2}$/;

/** Só letras e números, em maiúsculas. */
export const normalizeDocument = (typed: string): string =>
	typed.replace(/[^\p{L}\p{N}]/gu, '').toUpperCase();

/** Reconhece um documento já normalizado, com os dígitos verificadores corretos. */
export function documentKind(document: string): DocumentKind | undefined {
	// Com todos iguais os dígitos fecham, mas o número não existe.
	if (new Set(document).size < 2) return undefined;
	if (CPF.test(document)) return checksOut(document, 9, 11) ? 'cpf' : undefined;
	if (CNPJ.test(document)) return checksOut(document, 12, 9) ? 'cnpj' : undefined;
	return undefined;
}

function checksOut(document: string, base: number, highestWeight: number): boolean {
	return [base, base + 1].every(
		(end) => checkDigit(document.slice(0, end), highestWeight) === Number(document[end])
	);
}

/** `0` vale 0 e `A` vale 17. Da direita para a esquerda, os pesos vão de 2 ao maior e recomeçam. */
function checkDigit(text: string, highestWeight: number): number {
	const sum = [...text]
		.reverse()
		.reduce(
			(total, char, index) =>
				total + (char.charCodeAt(0) - 48) * (2 + (index % (highestWeight - 1))),
			0
		);
	const rest = sum % 11;
	return rest < 2 ? 0 : 11 - rest;
}

/** Documento da API com a pontuação de costume. */
export const formatDocument = (document: string): string =>
	document.length === 11
		? document.replace(/^(.{3})(.{3})(.{3})(.{2})$/, '$1.$2.$3-$4')
		: document.replace(/^(.{2})(.{3})(.{3})(.{4})(.{2})$/, '$1.$2.$3/$4-$5');

export const formatPostalCode = (postalCode: string): string =>
	postalCode.replace(/^(\d{5})(\d{3})$/, '$1-$2');
