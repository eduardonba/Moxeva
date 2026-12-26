import { describe, expect, it } from 'vitest';
import { addressLines, describeCustomer, toCustomerForm, type Customer } from './customer.js';

const address = {
	postal_code: '01310100',
	street: 'Avenida Paulista',
	number: '1000',
	complement: null,
	district: 'Bela Vista',
	city: 'São Paulo',
	state: 'SP'
};
const customer: Customer = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	kind: 'person',
	name: 'Bia Souza',
	document: '52998224725',
	email: null,
	phone: '(11) 98765-4321',
	address,
	notes: null,
	revision: 3,
	archived: false,
	contacts: [],
	in_use: false,
	created_at: '2026-12-24T12:00:00Z',
	updated_at: '2026-12-24T12:00:00Z'
};

describe('toCustomerForm', () => {
	it('mostra o cadastro como a pessoa o escreveria, e vazio onde não há nada', () => {
		expect(toCustomerForm(customer)).toEqual({
			kind: 'person',
			name: 'Bia Souza',
			document: '529.982.247-25',
			email: '',
			phone: '(11) 98765-4321',
			postal_code: '01310-100',
			street: 'Avenida Paulista',
			number: '1000',
			complement: '',
			district: 'Bela Vista',
			city: 'São Paulo',
			state: 'SP',
			notes: '',
			revision: 3
		});
	});

	it('sem endereço, os campos dele ficam vazios', () => {
		expect(toCustomerForm({ ...customer, address: null })).toMatchObject({
			postal_code: '',
			street: '',
			state: ''
		});
	});
});

describe('describeCustomer', () => {
	it('a pontuação não conta como mudança', () => {
		const form = toCustomerForm(customer);
		const typed = { ...form, document: '52998224725', postal_code: '01310100' };
		expect(describeCustomer(typed)).toEqual(describeCustomer(form));
	});

	it('diz cada campo com o nome que ele tem na tela', () => {
		const fields = describeCustomer(toCustomerForm(customer));
		expect(fields[0]).toEqual({ label: 'Tipo', value: 'Pessoa' });
		expect(fields[2]).toEqual({ label: 'CPF ou CNPJ', value: '529.982.247-25' });
		expect(fields).toHaveLength(13);
	});
});

describe('addressLines', () => {
	it('só com o que foi preenchido, sem separador sobrando', () => {
		expect(addressLines(address)).toEqual([
			'Avenida Paulista, 1000',
			'Bela Vista, São Paulo - SP',
			'CEP 01310-100'
		]);
		const nothing = {
			postal_code: null,
			street: null,
			number: null,
			complement: null,
			district: null,
			city: null,
			state: null
		};
		expect(addressLines({ ...nothing, city: 'Natal' })).toEqual(['Natal']);
		expect(addressLines(nothing)).toEqual([]);
	});
});
