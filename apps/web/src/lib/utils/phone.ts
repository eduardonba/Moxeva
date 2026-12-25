/** O número de fato: do primeiro ao último algarismo, sem letras no meio. */
const NUMBER = /\+?\d(?:[\d\s().-]*\d)?/g;

/**
 * Endereço que liga para um telefone escrito à mão, como `(11) 3333-4444 ramal 12`. O ramal fica de
 * fora: ele é digitado depois que atendem.
 */
export function telHref(phone: string): string | undefined {
	const number = phone
		.match(NUMBER)
		?.map((part) => part.replace(/[^\d+]/g, ''))
		.find((part) => part.replace('+', '').length >= 8);
	return number && `tel:${number}`;
}
