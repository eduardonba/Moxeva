import type { components } from '#lib/api/schema.js';
import { documentKind } from '#lib/utils/document.js';
import {
	documentField,
	longText,
	optionalEmail,
	optionalText,
	phoneField,
	postalCodeField,
	requiredText,
	revisionField,
	stateField
} from './record-fields.js';
import { z } from './zod.js';

type Schemas = components['schemas'];

export const CUSTOMER_KINDS = [
	'person',
	'company'
] as const satisfies readonly Schemas['CustomerKind'][];

/** Cliente como nos campos da tela: tudo num nível só, e vazio no que não foi preenchido. */
export const customerSchema = z
	.object({
		kind: z._default(z.enum(CUSTOMER_KINDS, 'Escolha Pessoa ou Empresa.'), 'person'),
		name: requiredText(120, 'Informe o nome.'),
		document: documentField,
		email: optionalEmail,
		phone: phoneField,
		postal_code: postalCodeField,
		street: optionalText(120),
		number: optionalText(120),
		complement: optionalText(120),
		district: optionalText(120),
		city: optionalText(120),
		state: stateField,
		notes: longText(2000),
		revision: revisionField
	})
	.check(
		z.refine(({ kind, document }) => kind !== 'person' || documentKind(document) !== 'cnpj', {
			path: ['document'],
			message: 'Este é um CNPJ. Para usá-lo, escolha Empresa.'
		}),
		z.refine(({ kind, document }) => kind !== 'company' || documentKind(document) !== 'cpf', {
			path: ['document'],
			message: 'Este é um CPF. Para usá-lo, escolha Pessoa.'
		})
	);

export type CustomerData = z.output<typeof customerSchema>;

const ADDRESS_FIELDS = [
	'postal_code',
	'street',
	'number',
	'complement',
	'district',
	'city',
	'state'
] as const satisfies readonly (keyof Schemas['Address'] & keyof CustomerData)[];

/** Para a API, campo vazio é `null`, e um endereço todo vazio também. */
export function toCustomerBody(data: CustomerData): Schemas['CustomerInput'] {
	const address = Object.fromEntries(
		ADDRESS_FIELDS.map((field) => [field, data[field] || null])
	) as Schemas['Address'];
	return {
		kind: data.kind,
		name: data.name,
		document: data.document || null,
		email: data.email || null,
		phone: data.phone || null,
		address: ADDRESS_FIELDS.some((field) => address[field]) ? address : null,
		notes: data.notes || null
	};
}

export const contactSchema = z.object({
	name: requiredText(120, 'Informe o nome.'),
	role: optionalText(80),
	email: optionalEmail,
	phone: phoneField
});

export type ContactData = z.output<typeof contactSchema>;

export const toContactBody = (data: ContactData): Schemas['ContactInput'] => ({
	name: data.name,
	role: data.role || null,
	email: data.email || null,
	phone: data.phone || null
});
