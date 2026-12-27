/** Endereço de um cliente ou da própria empresa: os mesmos campos, com as mesmas regras. */
import type { components } from '#lib/api/schema.js';
import { formatPostalCode } from '#lib/utils/document.js';
import { optionalText, postalCodeField, stateField } from './record-fields.js';

type Address = components['schemas']['Address'];

export const addressFields = {
	postal_code: postalCodeField,
	street: optionalText(120),
	number: optionalText(120),
	complement: optionalText(120),
	district: optionalText(120),
	city: optionalText(120),
	state: stateField
};

export type AddressData = Record<keyof Address, string>;

const NAMES = Object.keys(addressFields) as (keyof Address)[];

/** Para a API, campo vazio é `null`, e um endereço todo vazio também. */
export function toAddress(data: AddressData): Address | null {
	if (!NAMES.some((name) => data[name])) return null;
	return Object.fromEntries(NAMES.map((name) => [name, data[name] || null])) as Address;
}

/** Endereço da API como nos campos da tela. */
export const toAddressForm = (address: Address | null): AddressData =>
	({
		...Object.fromEntries(NAMES.map((name) => [name, address?.[name] ?? ''])),
		postal_code: formatPostalCode(address?.postal_code ?? '')
	}) as AddressData;
