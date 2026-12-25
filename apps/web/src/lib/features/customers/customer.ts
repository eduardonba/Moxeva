import type { components } from '#lib/api/schema.js';
import { CUSTOMER_KINDS, type ContactData, type CustomerData } from '#lib/schemas/customer.js';
import type { DescribedField } from '#lib/utils/api-form.js';
import { formatDocument, formatPostalCode, normalizeDocument } from '#lib/utils/document.js';

type Schemas = components['schemas'];
export type Customer = Schemas['CustomerDetails'];
export type CustomerKind = Schemas['CustomerKind'];

export const KIND_LABEL: Record<CustomerKind, string> = { person: 'Pessoa', company: 'Empresa' };

export const KIND_OPTIONS = CUSTOMER_KINDS.map((value) => ({ value, label: KIND_LABEL[value] }));

export const DOCUMENT_LABEL: Record<CustomerKind, string> = { person: 'CPF', company: 'CNPJ' };

/** Cliente da API como nos campos da tela. */
export function toCustomerForm(customer: Customer): CustomerData {
	const { address } = customer;
	return {
		kind: customer.kind,
		name: customer.name,
		document: formatDocument(customer.document ?? ''),
		email: customer.email ?? '',
		phone: customer.phone ?? '',
		postal_code: formatPostalCode(address?.postal_code ?? ''),
		street: address?.street ?? '',
		number: address?.number ?? '',
		complement: address?.complement ?? '',
		district: address?.district ?? '',
		city: address?.city ?? '',
		state: address?.state ?? '',
		notes: customer.notes ?? '',
		revision: customer.revision
	};
}

/** Cada campo como a pessoa o lê, para mostrar o que mudou. A pontuação não conta como mudança. */
export const describeCustomer = (data: CustomerData): DescribedField[] => [
	{ label: 'Tipo', value: KIND_LABEL[data.kind] },
	{ label: 'Nome', value: data.name },
	{ label: 'CPF ou CNPJ', value: formatDocument(normalizeDocument(data.document)) },
	{ label: 'E-mail', value: data.email },
	{ label: 'Telefone', value: data.phone },
	{ label: 'CEP', value: formatPostalCode(data.postal_code) },
	{ label: 'Rua', value: data.street },
	{ label: 'Número', value: data.number },
	{ label: 'Complemento', value: data.complement },
	{ label: 'Bairro', value: data.district },
	{ label: 'Cidade', value: data.city },
	{ label: 'Estado', value: data.state },
	{ label: 'Observações', value: data.notes }
];

/** Endereço em linhas, só com o que foi preenchido. */
export function addressLines(address: Schemas['Address']): string[] {
	const join = (parts: (string | null)[], separator: string) =>
		parts.filter(Boolean).join(separator);
	return [
		join([address.street, address.number, address.complement], ', '),
		join([address.district, join([address.city, address.state], ' - ')], ', '),
		address.postal_code && `CEP ${formatPostalCode(address.postal_code)}`
	].filter((line): line is string => Boolean(line));
}

export const toContactForm = ({ name, role, email, phone }: Schemas['Contact']): ContactData => ({
	name,
	role: role ?? '',
	email: email ?? '',
	phone: phone ?? ''
});
