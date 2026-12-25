import { describe, expect, it } from 'vitest';
import { catalogSchema, toCatalogBody } from './catalog.js';
import { contactSchema, customerSchema, toContactBody, toCustomerBody } from './customer.js';

type Parse = {
	safeParse: (input: unknown) => {
		data?: unknown;
		error?: { issues: { path: PropertyKey[]; message: string }[] };
	};
};

const issues = (schema: Parse, input: unknown) =>
	Object.fromEntries(
		schema.safeParse(input).error?.issues.map(({ path, message }) => [path[0], message]) ?? []
	);

const customer = {
	kind: 'person',
	name: 'Ana',
	document: '',
	email: '',
	phone: '',
	postal_code: '',
	street: '',
	number: '',
	complement: '',
	district: '',
	city: '',
	state: '',
	notes: '',
	revision: 0
};
const item = {
	kind: 'service',
	code: '',
	name: 'Consulta',
	description: '',
	unit: 'hora',
	unit_price: '10,00',
	revision: 0
};

describe('customerSchema', () => {
	it('só o nome é obrigatório', () => {
		expect(customerSchema.parse(customer)).toEqual(customer);
		expect(issues(customerSchema, { ...customer, name: '  ' })).toEqual({
			name: 'Informe o nome.'
		});
	});

	it('explica o que corrigir em cada campo', () => {
		const wrong = {
			...customer,
			name: 'a'.repeat(121),
			document: '529.982.247-26',
			email: 'ana',
			phone: '1234-567',
			postal_code: '0131010',
			street: 'a'.repeat(121),
			state: 'XX',
			notes: 'a'.repeat(2001)
		};
		expect(issues(customerSchema, wrong)).toEqual({
			name: 'Use no máximo 120 caracteres.',
			document: 'Confira o número. Ele não é um CPF nem um CNPJ.',
			email: 'Informe um e-mail válido.',
			phone: 'Use pelo menos 8 números, e no máximo 30 caracteres.',
			postal_code: 'O CEP tem 8 números.',
			street: 'Use no máximo 120 caracteres.',
			state: 'Escolha um estado.',
			notes: 'Use no máximo 2.000 caracteres.'
		});
	});

	// Os mesmos exemplos do teste da API.
	it.each([
		['person', '529.982.247-25', '52998224725'],
		['person', '111.444.777-35', '11144477735'],
		['company', '12.ABC.345/01DE-35', '12ABC34501DE35'],
		['company', '12.abc.345/01de-35', '12ABC34501DE35'],
		['company', '11.222.333/0001-81', '11222333000181']
	])('%s: aceita %s', (kind, document, normalized) => {
		expect(customerSchema.parse({ ...customer, kind, document })).toMatchObject({
			document: normalized
		});
	});

	it.each([
		'529.982.247-26',
		'529.982.247-15',
		'12.ABC.345/01DE-36',
		'111.111.111-11',
		'00.000.000/0000-00',
		'5299822472',
		'11.222.333/0001-8',
		'12.ABC.345/01DE-3A',
		'529.982.24A-25',
		'529.982.247-25é',
		'---'
	])('recusa %s', (document) => {
		expect(issues(customerSchema, { ...customer, document })).toHaveProperty('document');
	});

	it('diz qual tipo escolher quando o documento é do outro', () => {
		expect(issues(customerSchema, { ...customer, document: '12.ABC.345/01DE-35' })).toEqual({
			document: 'Este é um CNPJ. Para usá-lo, escolha Empresa.'
		});
		const company = { ...customer, kind: 'company', document: '529.982.247-25' };
		expect(issues(customerSchema, company)).toEqual({
			document: 'Este é um CPF. Para usá-lo, escolha Pessoa.'
		});
	});

	// O navegador manda as quebras de linha com dois caracteres, e a pessoa só vê uma.
	it('nas observações, uma quebra de linha vale um caractere', () => {
		const notes = 'a\r\n'.repeat(1000);
		expect(customerSchema.parse({ ...customer, notes })).toMatchObject({
			notes: 'a\n'.repeat(1000).trim()
		});
	});

	// Costumam vir em texto colado. A API também os tira.
	it('o que não se vê não conta nem faz recusar um campo opcional', () => {
		const pasted = {
			...customer,
			email: '\u200Bana@x.com',
			phone: '\u202A(11) 98765-4321\u202C',
			postal_code: '\u200B01310-100',
			street: 'a'.repeat(120) + '\u00AD',
			city: 'São\u2028Paulo\uFEFF',
			notes: 'a'.repeat(1998) + '\u2028a\u2060'
		};
		expect(customerSchema.parse(pasted)).toMatchObject({
			email: 'ana@x.com',
			phone: '(11) 98765-4321',
			postal_code: '01310100',
			street: 'a'.repeat(120),
			city: 'São Paulo',
			notes: 'a'.repeat(1998) + '\na'
		});
	});

	it('monta o pedido: vazio vira nulo, e endereço em branco também', () => {
		const { revision, ...typed } = customer;
		expect(revision).toBe(0);
		const body = {
			kind: 'person',
			name: 'Ana',
			document: null,
			email: null,
			phone: null,
			address: null,
			notes: null
		};
		expect(toCustomerBody(customerSchema.parse(typed))).toEqual(body);
		const withAddress = customerSchema.parse({ ...customer, city: 'Santos', state: 'SP' });
		expect(toCustomerBody(withAddress)).toEqual({
			...body,
			address: {
				postal_code: null,
				street: null,
				number: null,
				complement: null,
				district: null,
				city: 'Santos',
				state: 'SP'
			}
		});
	});
});

describe('contactSchema', () => {
	it('só o nome é obrigatório, e vazio vira nulo', () => {
		const contact = contactSchema.parse({ name: ' Bia ', role: '', email: '', phone: '' });
		expect(toContactBody(contact)).toEqual({ name: 'Bia', role: null, email: null, phone: null });
		expect(issues(contactSchema, { ...contact, name: '', role: 'a'.repeat(81) })).toEqual({
			name: 'Informe o nome.',
			role: 'Use no máximo 80 caracteres.'
		});
	});
});

describe('catalogSchema', () => {
	it.each([
		['1.234,5', '1234.50'],
		['1234.50', '1234.50'],
		['0', '0.00'],
		['R$ 10', '10.00']
	])('preço %s vira %s', (unit_price, canonical) => {
		expect(catalogSchema.parse({ ...item, unit_price })).toMatchObject({ unit_price: canonical });
	});

	it('explica o que corrigir em cada campo', () => {
		for (const unit_price of ['12,345', 'dez', '-1', '1234.5']) {
			expect(issues(catalogSchema, { ...item, unit_price })).toEqual({
				unit_price: 'Digite um valor como 1.234,56.'
			});
		}
		const wrong = {
			...item,
			name: '',
			code: 'a'.repeat(41),
			unit: '',
			unit_price: ' ',
			description: 'a'.repeat(501)
		};
		expect(issues(catalogSchema, wrong)).toEqual({
			name: 'Informe o nome.',
			code: 'Use no máximo 40 caracteres.',
			unit: 'Informe a unidade.',
			unit_price: 'Informe o preço.',
			description: 'Use no máximo 500 caracteres.'
		});
	});

	it('monta o pedido', () => {
		expect(toCatalogBody(catalogSchema.parse(item))).toEqual({
			kind: 'service',
			code: null,
			name: 'Consulta',
			description: null,
			unit: 'hora',
			unit_price: '10.00'
		});
	});
});
