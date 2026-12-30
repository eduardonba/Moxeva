import { isActionFailure, isHttpError } from '@sveltejs/kit';
import { CONFIRMED } from '#lib/utils/action.js';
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

	describe('logo', () => {
		/** O formulário com um arquivo, que `serverEvent` não monta. */
		function upload(file: File | string | undefined, respond: () => Response) {
			const { event, send } = serverEvent(PATH, respond);
			const body = new FormData();
			if (file !== undefined) body.set('logo', file);
			const { url } = event as { url: URL };
			Object.assign(event as object, { request: new Request(url, { method: 'POST', body }) });
			return { event, send };
		}
		const image = (size = 4) => new File([new Uint8Array(size).fill(7)], 'l.png');
		const done = () => new Response(null, { status: 204 });
		const failure = async (value: unknown) => {
			const result = await value;
			return isActionFailure(result) ? [result.status, result.data] : result;
		};
		const refused = (status: number, text: string) => [
			status,
			{ place: 'logo', notice: { kind: 'error', text } }
		];

		it('manda a imagem sozinha, como veio', async () => {
			const { event, send } = upload(image(), done);
			expect(await actions.logo(event)).toEqual({
				place: 'logo',
				notice: { kind: 'success', text: 'Logo atualizada' }
			});
			const [request] = send.mock.calls[0];
			expect([request.method, new URL(request.url).pathname]).toEqual([
				'PUT',
				'/v1/t/atelie-lume/logo'
			]);
			expect(request.headers.get('content-type')).toBe('application/octet-stream');
			expect([...new Uint8Array(await request.arrayBuffer())]).toEqual([7, 7, 7, 7]);
		});

		it.each([
			['nada', undefined, 422, 'Escolha uma imagem.'],
			['arquivo vazio', image(0), 422, 'Escolha uma imagem.'],
			['um texto', 'x', 422, 'Escolha uma imagem.'],
			['mais de 1 MB', image(1_048_577), 413, 'A imagem passa de 1 MB. Use uma menor.']
		])('%s: recusa sem chamar a API', async (_, file, status, text) => {
			const { event, send } = upload(file, done);
			expect(await failure(actions.logo(event))).toEqual(refused(status, text));
			expect(send).not.toHaveBeenCalled();
		});

		it('acima do limite do próprio site: a mesma explicação', async () => {
			const { event } = upload(image(), done);
			const { request } = event as { request: Request };
			const broken = Object.assign(new Error('Payload Too Large'), { status: 413 });
			vi.spyOn(request, 'formData').mockRejectedValue(broken);
			expect(await failure(actions.logo(event))).toEqual(
				refused(413, 'A imagem passa de 1 MB. Use uma menor.')
			);
		});

		it.each([
			[problem(413, 'payload-too-large'), 413, 'A imagem passa de 1 MB. Use uma menor.'],
			[
				problem(422, 'validation', {
					errors: [{ field: 'logo', code: 'unsupported', message: 'Use uma imagem PNG ou JPEG.' }]
				}),
				422,
				'Use uma imagem PNG ou JPEG.'
			],
			[problem(403, 'forbidden'), 403, 'Sua função nesta empresa não permite fazer isso.'],
			[problem(429, 'rate-limited'), 429, 'Tentativas demais. Tente de novo em 1 minuto.']
		])('a recusa da API volta no campo: %#', async (response, status, text) => {
			const { event } = upload(image(), () => response);
			expect(await failure(actions.logo(event))).toEqual(refused(status, text));
		});

		it('sem a confirmação, pergunta antes de remover', async () => {
			const { event, send } = serverEvent(PATH, done);
			expect(await actions['remover-logo'](event)).toEqual({ place: 'logo', confirming: true });
			expect(send).not.toHaveBeenCalled();
		});

		it('remove', async () => {
			const { event, sent } = serverEvent(PATH, done, { body: CONFIRMED });
			expect(await actions['remover-logo'](event)).toEqual({
				place: 'logo',
				notice: { kind: 'success', text: 'Logo removida' }
			});
			expect(await sent()).toEqual([['DELETE', '/logo', null]]);
		});
	});
});
