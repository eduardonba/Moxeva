import { isHttpError, isRedirect } from '@sveltejs/kit';
import { describe, expect, it } from 'vitest';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { failLoad, loginPath, readProblem, type Problem } from './problem.js';

const url = new URL('https://app.exemplo/conta/seguranca?/trocar');

function read(status: number, problem?: Partial<Problem>, headers: HeadersInit = {}) {
	const body = problem && ({ title: '', status, ...problem } as Problem);
	return readProblem({ url }, new Response(null, { status, headers }), body);
}

describe('readProblem', () => {
	it('422 vira mensagem em cada campo', () => {
		const errors = [
			{ field: 'email', code: 'invalid_email', message: 'Informe um e-mail válido.' },
			{ field: 'name', code: 'required', message: 'Informe seu nome.' }
		];
		expect(read(422, { type: 'validation', errors })).toEqual({
			status: 422,
			fields: { email: 'Informe um e-mail válido.', name: 'Informe seu nome.' }
		});
	});

	it('422 sem campos vira mensagem geral, para não falhar em silêncio', () => {
		expect(read(422, { type: 'validation' }).message).toBe(UNAVAILABLE_MESSAGE);
	});

	it.each([
		['1', 'em 1 minuto.'],
		['60', 'em 1 minuto.'],
		['61', 'em 2 minutos.'],
		['3600', 'em 60 minutos.'],
		['', 'em 1 minuto.']
	])('429 com espera de %s s diz os minutos', (retryAfter, ending) => {
		const { message, status } = read(429, undefined, { 'retry-after': retryAfter });
		expect(status).toBe(429);
		expect(message).toBe(`Tentativas demais. Tente de novo ${ending}`);
	});

	it('senha errada não diz qual dos dois campos está errado', () => {
		const result = read(401, { type: 'invalid-credentials' });
		expect(result).toEqual({ status: 401, fields: {}, message: 'E-mail ou senha incorretos.' });
	});

	it.each([
		[403, 'forbidden', 'Sua função nesta empresa não permite fazer isso.'],
		[403, 'tenant-suspended', 'A empresa está suspensa. Dá para ler e baixar, mas não para mudar.'],
		[
			409,
			'tenant-unavailable',
			'Não é possível entrar nesta empresa agora. Fale com quem convidou você: este convite continua valendo até vencer.'
		],
		[404, 'not-found', 'Isto não existe mais ou você não tem mais acesso.'],
		[409, 'tenant-limit', 'Você já é Dono de 5 empresas, o máximo por enquanto.'],
		[409, 'last-owner', 'Você é o único Dono. Torne outra pessoa Dono antes de sair.'],
		[409, 'invitation-limit', 'Já há 50 convites em aberto. Cancele algum antes de enviar outro.'],
		[409, 'invitation-other-email', 'Este convite é para outro e-mail.'],
		[
			409,
			'customer-limit',
			'A empresa já tem 10.000 clientes, contando os arquivados, o máximo por enquanto.'
		],
		[
			409,
			'no-seat',
			'A empresa está sem vagas. Fale com quem convidou você: este convite continua valendo até vencer.'
		],
		[409, 'catalog-limit', 'O catálogo já tem 5.000 itens, o máximo por enquanto.'],
		[409, 'contact-limit', 'Este cliente já tem 10 contatos, o máximo por enquanto.'],
		[409, 'budget-limit', 'A empresa já tem 20.000 orçamentos, o máximo por enquanto.'],
		[409, 'customer-archived', 'O cliente está arquivado. Desarquive-o antes de duplicar.'],
		[409, 'in-use', 'Já está em um orçamento, então só pode ser arquivado.'],
		[409, 'draft-exists', 'Este orçamento já tem um rascunho de proposta.'],
		[
			409,
			'already-approved',
			'Uma proposta deste orçamento já foi aprovada. Para mudar algo, duplique o orçamento.'
		],
		[
			409,
			'proposal-limit',
			'Este orçamento já tem 20 versões, o máximo por enquanto. Duplique-o para continuar.'
		],
		[409, 'not-draft', 'Esta proposta já foi enviada e não muda mais.'],
		[409, 'proposal-closed', 'Esta proposta não está mais em aberto.'],
		[409, 'budget-archived', 'O orçamento está arquivado. Desarquive-o antes.'],
		[409, 'proposal-sent', 'Há uma proposta esperando resposta. Cancele-a antes de arquivar.'],
		[409, 'has-proposals', 'Este orçamento tem proposta, então só pode ser arquivado.'],
		[
			409,
			'link-key-changed',
			'Este link continua funcionando para o cliente, mas não dá mais para copiá-lo. Troque o link para ter um novo.'
		]
	])('%i %s explica o motivo', (status, type, message) => {
		expect(read(status, { type })).toEqual({ status, fields: {}, message });
	});

	it('sessão encerrada manda entrar e voltar para a página, sem repetir a action', () => {
		try {
			read(401, { type: 'unauthenticated' });
			expect.unreachable();
		} catch (cause) {
			if (!isRedirect(cause)) throw cause;
			expect([cause.status, cause.location]).toEqual([303, '/entrar?voltar=%2Fconta%2Fseguranca']);
		}
	});

	it.each<[NonNullable<Problem['limit']>, string]>([
		[
			{ resource: 'members', plan: 'Grátis', max: 2, used: 2, largest: false },
			'O plano Grátis vai até 2 pessoas, contando os convites em aberto, e a empresa já tem 2. Um Dono pode mudar de plano.'
		],
		[
			{ resource: 'members', plan: 'Equipe', max: 20, used: 21, largest: true },
			'O plano Equipe vai até 20 pessoas, contando os convites em aberto, e a empresa já tem 21. É o maior plano.'
		],
		[
			{ resource: 'customers', plan: 'Profissional', max: 1000, used: 1000, largest: false },
			'O plano Profissional vai até 1.000 clientes ativos, e a empresa já tem 1.000. Arquive algum, ou peça a um Dono para mudar de plano.'
		],
		[
			{ resource: 'customers', plan: 'Solo', max: 1, used: 3, largest: true },
			'O plano Solo vai até 1 cliente ativo, e a empresa já tem 3. Arquive algum.'
		],
		[
			{ resource: 'proposals', plan: 'Grátis', max: 10, used: 12, largest: false },
			'O plano Grátis vai até 10 propostas por mês, e a empresa já enviou 12. A contagem recomeça no dia 1º, ou um Dono pode mudar de plano.'
		]
	])('limite do plano diz o limite, o uso e a saída', (limit, message) => {
		expect(read(409, { type: 'plan-limit', limit })).toEqual({ status: 409, fields: {}, message });
	});

	it('limite do plano sem os números vira mensagem geral', () => {
		expect(read(409, { type: 'plan-limit' }).message).toBe(UNAVAILABLE_MESSAGE);
	});

	// O tipo vem da API, mas só vale com o status dele.
	it('um tipo conhecido com outro status vira mensagem geral', () => {
		expect(read(500, { type: 'last-owner' }).message).toBe(UNAVAILABLE_MESSAGE);
		expect(read(409, { type: 'constructor' }).message).toBe(UNAVAILABLE_MESSAGE);
	});

	it.each([500, 502, 503, 504, 400])('%i vira mensagem geral, sem detalhes', (status) => {
		expect(read(status, { type: 'internal-error', title: 'detalhe interno' })).toEqual({
			status: 503,
			fields: {},
			message: UNAVAILABLE_MESSAGE
		});
	});
});

describe('failLoad', () => {
	it.each([
		['empresa inexistente ou alheia', 404, 'not-found', 404],
		['função sem permissão', 403, 'forbidden', 403],
		['API fora do ar', 502, undefined, 503],
		['origem recusada, que é defeito nosso', 403, 'origin-mismatch', 503],
		['resposta que não é da API', 404, undefined, 503]
	])('%s: página de erro com o status certo', (_, status, type, expected) => {
		const error = type && { type, title: '', status };
		try {
			failLoad({ url }, { response: new Response(null, { status }), error });
			expect.unreachable();
		} catch (cause) {
			expect(isHttpError(cause, expected)).toBe(true);
		}
	});
});

describe('loginPath', () => {
	it('mantém os outros parâmetros', () => {
		expect(loginPath(new URL('https://app.exemplo/x?a=1&/salvar&b=2'))).toBe(
			`/entrar?voltar=${encodeURIComponent('/x?a=1&b=2')}`
		);
	});
});
