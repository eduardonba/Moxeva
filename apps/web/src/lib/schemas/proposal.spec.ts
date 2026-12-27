import { describe, expect, it } from 'vitest';
import { proposalSchema, toProposalBody } from './proposal.js';
import { profileSchema, toProfileBody } from './profile.js';

const typed = { title: ' Reforma  da loja ', intro: '', terms: '', valid_until: '', revision: 2 };
const errorsOf = (schema: typeof proposalSchema | typeof profileSchema, data: object) => {
	const result = schema.safeParse(data);
	return result.success
		? {}
		: Object.fromEntries(result.error.issues.map(({ path, message }) => [path.join('.'), message]));
};

describe('proposta', () => {
	it('vazio vira null, e as quebras de linha valem uma', () => {
		const data = proposalSchema.parse({ ...typed, terms: 'a\r\nb', valid_until: '2027-01-31' });
		expect(toProposalBody(data)).toEqual({
			revision: 2,
			proposal: { title: 'Reforma da loja', intro: null, terms: 'a\nb', valid_until: '2027-01-31' }
		});
		expect(toProposalBody(proposalSchema.parse(typed)).proposal.valid_until).toBeNull();
	});

	it('os limites são os da API', () => {
		expect(
			errorsOf(proposalSchema, {
				title: '',
				intro: 'é'.repeat(5001),
				terms: 'é'.repeat(10_001),
				valid_until: '2027-02-31',
				revision: 1
			})
		).toEqual({
			title: 'Informe o título.',
			intro: 'Use no máximo 5.000 caracteres.',
			terms: 'Use no máximo 10.000 caracteres.',
			valid_until: 'Informe uma data que exista.'
		});
		const longest = { ...typed, intro: 'é'.repeat(5000), terms: 'é'.repeat(10_000) };
		expect(errorsOf(proposalSchema, longest)).toEqual({});
	});

	// Quem decide se passou é o banco, e só no envio.
	it('uma validade que já passou pode ser salva', () => {
		expect(errorsOf(proposalSchema, { ...typed, valid_until: '2020-01-01' })).toEqual({});
	});
});

describe('dados da empresa', () => {
	const empty = {
		legal_name: '',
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
		proposal_terms: ''
	};

	it('tudo vazio vale, e vira null', () => {
		expect(toProfileBody(profileSchema.parse(empty))).toEqual({
			legal_name: null,
			document: null,
			email: null,
			phone: null,
			address: null,
			proposal_terms: null
		});
	});

	it('aceita CPF ou CNPJ, e o endereço vai junto', () => {
		const data = profileSchema.parse({ ...empty, document: '529.982.247-25', city: 'São Paulo' });
		const body = toProfileBody(data);
		expect(body.document).toBe('52998224725');
		expect(body.address).toMatchObject({ city: 'São Paulo', street: null });
	});

	it('cada campo diz o que está errado', () => {
		const wrong = { ...empty, document: '11.222.333/0001-00', email: 'x', phone: '1', state: 'XX' };
		expect(errorsOf(profileSchema, wrong)).toEqual({
			document: 'Confira o número. Ele não é um CPF nem um CNPJ.',
			email: 'Informe um e-mail válido.',
			phone: 'Use pelo menos 8 números, e no máximo 30 caracteres.',
			state: 'Escolha um estado.'
		});
	});
});
