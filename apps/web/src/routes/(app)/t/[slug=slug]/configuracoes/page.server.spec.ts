import { isActionFailure, isHttpError } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { problem, serverEvent, thrown } from '../../../../../test/server-event.js';
import { actions, load } from './+page.server.js';

const PATH = '/configuracoes';
const PROFILE = {
	legal_name: 'Lume Ltda.',
	document: '11222333000181',
	email: null,
	phone: null,
	address: {
		postal_code: '01310100',
		street: 'Avenida Paulista',
		number: null,
		complement: null,
		district: null,
		city: 'São Paulo',
		state: 'SP'
	},
	proposal_terms: 'Sinal de 50%'
};
const FIELDS = {
	legal_name: ' Lume  Ltda. ',
	document: '11.222.333/0001-81',
	email: '',
	phone: '',
	postal_code: '01310-100',
	street: 'Avenida Paulista',
	number: '',
	complement: '',
	district: '',
	city: 'São Paulo',
	state: 'SP',
	proposal_terms: 'Sinal de 50%'
};

afterEach(() => vi.unstubAllGlobals());

describe('configurações da empresa', () => {
	it('quem pode alterar recebe os dois formulários com o que está salvo', async () => {
		const { event, sent } = serverEvent(PATH, () => Response.json(PROFILE), {
			permissions: ['tenant.update']
		});
		expect(await load(event)).toMatchObject({
			nameForm: { data: { name: 'Ateliê Lume' } },
			profileForm: {
				data: {
					legal_name: 'Lume Ltda.',
					document: '11.222.333/0001-81',
					email: '',
					postal_code: '01310-100',
					number: '',
					state: 'SP',
					proposal_terms: 'Sinal de 50%'
				}
			}
		});
		expect(await sent()).toEqual([['GET', '/profile', null]]);
	});

	it('quem não pode alterar recebe 403, sem nem pedir os dados', async () => {
		const { event, send } = serverEvent(PATH, () => Response.json(PROFILE), {
			permissions: ['members.read']
		});
		expect(isHttpError(await thrown(load(event)), 403)).toBe(true);
		expect(send).not.toHaveBeenCalled();
	});

	it('renomeia a empresa do endereço', async () => {
		const renamed = () => Response.json({ slug: 'atelie-lume', name: 'Lume', permissions: [] });
		const { event, sent } = serverEvent(PATH, renamed, { body: { name: '  Lume ' } });
		expect(await actions.nome(event)).toMatchObject({
			form: { message: { kind: 'success', text: 'Nome da empresa atualizado' } }
		});
		expect(await sent()).toEqual([['PATCH', '', { name: 'Lume' }]]);
	});

	it('salva os dados, sem mexer no nome', async () => {
		const { event, sent } = serverEvent(PATH, () => Response.json(PROFILE), { body: FIELDS });
		expect(await actions.dados(event)).toMatchObject({
			form: { message: { kind: 'success', text: 'Dados da empresa atualizados' } }
		});
		expect(await sent()).toEqual([['PUT', '/profile', PROFILE]]);
	});

	it('um CNPJ que não existe avisa no campo, sem chamar a API', async () => {
		const { event, send } = serverEvent(PATH, () => Response.json(PROFILE), {
			body: { ...FIELDS, document: '11.222.333/0001-80' }
		});
		const failure = await actions.dados(event);
		if (!isActionFailure(failure)) return expect.unreachable();
		expect(failure.data).toMatchObject({
			form: { errors: { document: ['Confira o número. Ele não é um CPF nem um CNPJ.'] } }
		});
		expect(send).not.toHaveBeenCalled();
	});

	// A tela já esconde os formulários, mas quem decide é a API: a função pode ter mudado agora.
	it.each([
		['nome', { name: 'Lume' }],
		['dados', FIELDS]
	] as const)('a recusa da API volta no formulário de %s', async (action, body) => {
		const { event } = serverEvent(PATH, () => problem(403, 'forbidden'), { body });
		const failure = await actions[action](event);
		if (!isActionFailure(failure)) return expect.unreachable();
		expect(failure.status).toBe(403);
		expect(failure.data).toMatchObject({
			form: {
				valid: false,
				message: { kind: 'error', text: 'Sua função nesta empresa não permite fazer isso.' }
			}
		});
	});
});
