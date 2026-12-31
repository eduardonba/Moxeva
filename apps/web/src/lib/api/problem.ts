/** O que a pessoa lê em cada recusa da API. Vale no servidor do site e no navegador. */
import { formatCount, formatWhole } from '#lib/utils/format.js';
import {
	FORBIDDEN_MESSAGE,
	IN_USE_MESSAGE,
	NOT_FOUND_MESSAGE,
	SUSPENDED_MESSAGE,
	UNAVAILABLE_MESSAGE
} from '#lib/config/messages.js';
import type { components } from './schema.js';

export type Problem = components['schemas']['Problem'];

export interface FormProblem {
	/** Status HTTP da resposta do formulário. */
	status: number;
	/** Mensagens por campo, já em português. */
	fields: Record<string, string>;
	/** Mensagem geral, quando o problema não é de um campo. */
	message?: string;
}

function waitMessage(retryAfter: string | null): string {
	const seconds = Number(retryAfter);
	const minutes = Number.isFinite(seconds) && seconds > 0 ? Math.ceil(seconds / 60) : 1;
	return `Tentativas demais. Tente de novo em ${minutes} ${minutes === 1 ? 'minuto' : 'minutos'}.`;
}

export const ALREADY_APPROVED =
	'Uma proposta deste orçamento já foi aprovada. Para mudar algo, duplique o orçamento.';

/** Uma resposta que não está aqui é defeito, e não uma recusa. */
const KNOWN = new Map([
	['invalid-credentials', { status: 401, message: 'E-mail ou senha incorretos.' }],
	['forbidden', { status: 403, message: FORBIDDEN_MESSAGE }],
	['tenant-suspended', { status: 403, message: SUSPENDED_MESSAGE }],
	[
		'tenant-unavailable',
		{
			status: 409,
			message:
				'Não é possível entrar nesta empresa agora. Fale com quem convidou você: este convite continua valendo até vencer.'
		}
	],
	['not-found', { status: 404, message: NOT_FOUND_MESSAGE }],
	[
		'tenant-limit',
		{ status: 409, message: 'Você já é Dono de 5 empresas, o máximo por enquanto.' }
	],
	// Só acontece com quem sai: para mudar ou remover um Dono é preciso ser outro.
	[
		'last-owner',
		{ status: 409, message: 'Você é o único Dono. Torne outra pessoa Dono antes de sair.' }
	],
	[
		'invitation-limit',
		{
			status: 409,
			message: 'Já há 50 convites em aberto. Cancele algum antes de enviar outro.'
		}
	],
	[
		'no-seat',
		{
			status: 409,
			message:
				'A empresa está sem vagas. Fale com quem convidou você: este convite continua valendo até vencer.'
		}
	],
	['invitation-other-email', { status: 409, message: 'Este convite é para outro e-mail.' }],
	[
		'customer-limit',
		{
			status: 409,
			message: 'A empresa já tem 10.000 clientes, contando os arquivados, o máximo por enquanto.'
		}
	],
	[
		'catalog-limit',
		{ status: 409, message: 'O catálogo já tem 5.000 itens, o máximo por enquanto.' }
	],
	[
		'contact-limit',
		{ status: 409, message: 'Este cliente já tem 10 contatos, o máximo por enquanto.' }
	],
	[
		'budget-limit',
		{ status: 409, message: 'A empresa já tem 20.000 orçamentos, o máximo por enquanto.' }
	],
	[
		'customer-archived',
		{ status: 409, message: 'O cliente está arquivado. Desarquive-o antes de duplicar.' }
	],
	['in-use', { status: 409, message: IN_USE_MESSAGE }],
	['draft-exists', { status: 409, message: 'Este orçamento já tem um rascunho de proposta.' }],
	[
		'already-approved',
		{
			status: 409,
			message: ALREADY_APPROVED
		}
	],
	[
		'proposal-limit',
		{
			status: 409,
			message: 'Este orçamento já tem 20 versões, o máximo por enquanto. Duplique-o para continuar.'
		}
	],
	['proposal-draft', { status: 409, message: 'Gere o link antes de baixar o PDF.' }],
	['not-draft', { status: 409, message: 'Esta proposta já foi enviada e não muda mais.' }],
	['proposal-closed', { status: 409, message: 'Esta proposta não está mais em aberto.' }],
	['budget-archived', { status: 409, message: 'O orçamento está arquivado. Desarquive-o antes.' }],
	[
		'proposal-sent',
		{
			status: 409,
			message: 'Há uma proposta esperando resposta. Cancele-a antes de arquivar.'
		}
	],
	[
		'has-proposals',
		{ status: 409, message: 'Este orçamento tem proposta, então só pode ser arquivado.' }
	],
	[
		'link-key-changed',
		{
			status: 409,
			message:
				'Este link continua funcionando para o cliente, mas não dá mais para copiá-lo. Troque o link para ter um novo.'
		}
	]
]);

type PlanLimit = NonNullable<Problem['limit']>;

/** O limite, o uso de agora e a saída. Com um plano menor, o uso pode ser maior que o limite. */
function describeLimit({ resource, plan, max, used, largest }: PlanLimit): string {
	const upTo = `O plano ${plan} vai até `;
	const now = formatWhole(used);
	switch (resource) {
		case 'members':
			return `${upTo}${formatCount(max, 'pessoa', 'pessoas')}, contando os convites em aberto, e a empresa já tem ${now}. ${largest ? 'É o maior plano.' : 'Um Dono pode mudar de plano.'}`;
		case 'customers':
			return `${upTo}${formatCount(max, 'cliente ativo', 'clientes ativos')}, e a empresa já tem ${now}. Arquive algum${largest ? '.' : ', ou peça a um Dono para mudar de plano.'}`;
		case 'proposals':
			return `${upTo}${formatCount(max, 'proposta', 'propostas')} por mês, e a empresa já enviou ${now}. A contagem recomeça no dia 1º${largest ? '.' : ', ou um Dono pode mudar de plano.'}`;
	}
}

export function describeProblem(response: Response, problem: Problem | undefined): FormProblem {
	const { status } = response;
	const ofField = status === 422 || (status === 409 && problem?.type === 'duplicate');
	if (ofField && problem?.errors?.length) {
		return {
			status,
			fields: Object.fromEntries(problem.errors.map(({ field, message }) => [field, message]))
		};
	}
	if (response.status === 429) {
		return { status: 429, fields: {}, message: waitMessage(response.headers.get('retry-after')) };
	}
	if (status === 409 && problem?.type === 'plan-limit' && problem.limit) {
		return { status, fields: {}, message: describeLimit(problem.limit) };
	}
	const known = KNOWN.get(problem?.type ?? '');
	if (known && known.status === response.status) return { fields: {}, ...known };
	return { status: 503, fields: {}, message: UNAVAILABLE_MESSAGE };
}
