/** O aviso de limite do plano nas cinco telas onde se cria: quando é pedido, e o que acontece se falha. */
import { isActionFailure } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FREE, subscriptionTo } from '#lib/features/billing/plan.fixture.js';
import { proposal } from '#lib/features/proposals/proposal.fixture.js';
import { CONFIRMED } from '#lib/utils/action.js';
import { problem, RECORD_ID, serverEvent } from '../../../../test/server-event.js';
import { actions as customerActions, load as customer } from './clientes/[id=uuid]/+page.server.js';
import {
	actions as newCustomerActions,
	load as newCustomer
} from './clientes/novo/+page.server.js';
import { actions as memberActions, load as members } from './membros/+page.server.js';
import { load as newBudget } from './orcamentos/novo/+page.server.js';
import {
	actions as proposalActions,
	load as proposalPage
} from './propostas/[id=uuid]/+page.server.js';

const FULL = subscriptionTo(FREE, { members: 2, customers: 50, proposals: 10 });
const empty = { items: [], page: 1, page_size: 25, total: 0, assignable_roles: [] };
const archived = { id: RECORD_ID, name: 'Velho', archived: true, contacts: [] };

const PEOPLE =
	'A empresa está no limite de 2 pessoas, contando os convites em aberto, do plano Grátis.';
const CUSTOMERS = 'A empresa está no limite de 50 clientes ativos do plano Grátis.';
const PROPOSALS = 'A empresa está no limite de 10 propostas por mês do plano Grátis.';

/** Responde à carga de cada tela, com `subscription` no lugar da consulta do plano. */
const respond = (subscription: () => Response, details: object) => (request: Request) => {
	const { pathname } = new URL(request.url);
	if (pathname.endsWith('/subscription')) return subscription();
	if (pathname.endsWith('/invitations')) return Response.json([]);
	return Response.json(/\/(members|budgets)$/.test(pathname) ? empty : details);
};

interface Screen {
	name: string;
	load: (event: never) => unknown;
	/** O que a pessoa precisa para abrir, e o que precisa para criar. */
	opens: string[];
	creates: string;
	details?: object;
	text: string;
}
const screens: Screen[] = [
	{
		name: 'clientes/novo',
		load: newCustomer,
		opens: ['customers.write'],
		creates: 'customers.write',
		text: CUSTOMERS
	},
	{
		name: 'clientes/[id], arquivado',
		load: customer,
		opens: [],
		creates: 'customers.write',
		details: archived,
		text: CUSTOMERS
	},
	{
		name: 'membros',
		load: members,
		opens: ['members.read'],
		creates: 'members.manage',
		text: PEOPLE
	},
	{
		name: 'orcamentos/novo',
		load: newBudget,
		opens: ['budgets.write'],
		creates: 'customers.write',
		text: CUSTOMERS
	},
	{
		name: 'propostas/[id], rascunho',
		load: proposalPage,
		opens: [],
		creates: 'proposals.write',
		details: proposal({ version: 1 }),
		text: PROPOSALS
	}
];
const open = async (screen: Screen, subscription: () => Response, permissions: string[]) => {
	const answer = respond(subscription, screen.details ?? {});
	const { event, sent } = serverEvent('/pagina', answer, { permissions });
	const data = (await screen.load(event)) as { planNotice?: string };
	const asked = (await sent()).filter(([, path]) => path === '/subscription').length;
	return { notice: data.planNotice, asked };
};

afterEach(() => vi.unstubAllGlobals());

describe.each(screens)('$name', (screen) => {
	const all = [...screen.opens, screen.creates];

	it('no limite, avisa quem pode criar', async () => {
		const outcome = await open(screen, () => Response.json(FULL), all);
		expect(outcome).toEqual({ notice: screen.text, asked: 1 });
	});

	it('longe do limite, não avisa', async () => {
		const outcome = await open(screen, () => Response.json(subscriptionTo(FREE)), all);
		expect(outcome.notice).toBeUndefined();
	});

	it('se a consulta falha, a página abre sem o aviso', async () => {
		vi.spyOn(console, 'error').mockImplementation(() => undefined);
		for (const failing of [() => problem(503, 'overloaded'), () => Response.error()]) {
			const outcome = await open(screen, failing, all);
			expect(outcome).toEqual({ notice: undefined, asked: 1 });
		}
	});

	it.skipIf(screen.opens.includes(screen.creates))('quem só lê nem pede', async () => {
		const outcome = await open(screen, () => Response.json(FULL), screen.opens);
		expect(outcome).toEqual({ notice: undefined, asked: 0 });
	});
});

it.each([
	['cliente ativo', customer, { ...archived, archived: false }],
	['segunda versão', proposalPage, proposal({ version: 2 })]
] as const)('%s não ocupa lugar: nem pede', async (_, load, details) => {
	const screen = { load, details } as unknown as Screen;
	const permissions = ['customers.write', 'proposals.write'];
	expect(await open(screen, () => Response.json(FULL), permissions)).toEqual({
		notice: undefined,
		asked: 0
	});
});

describe('recusa pelo limite', () => {
	const refuse = (resource: 'members' | 'customers' | 'proposals', max: number) => () =>
		problem(409, 'plan-limit', {
			limit: { resource, plan: 'Grátis', max, used: max, largest: false }
		});
	const refused = (result: unknown) => {
		if (!isActionFailure(result)) throw new Error('era para ser uma recusa');
		expect(result.status).toBe(409);
		return result.data;
	};

	it('cadastrar: o que foi digitado continua', async () => {
		const { event } = serverEvent('/clientes/novo', refuse('customers', 50), {
			body: { name: 'Ana', notes: 'Prefere e-mail', phone: '(11) 3333-4444' }
		});
		expect(refused(await newCustomerActions.default(event))).toMatchObject({
			form: {
				data: { name: 'Ana', notes: 'Prefere e-mail' },
				message: {
					kind: 'error',
					text: 'O plano Grátis vai até 50 clientes ativos, e a empresa já tem 50. Arquive algum, ou peça a um Dono para mudar de plano.'
				}
			}
		});
	});

	it('convidar: o e-mail e a função continuam', async () => {
		const { event } = serverEvent('/membros', refuse('members', 2), {
			body: { email: 'bia@exemplo.com', role: 'sales' }
		});
		expect(refused(await memberActions.convidar(event))).toMatchObject({
			form: {
				data: { email: 'bia@exemplo.com', role: 'sales' },
				message: { kind: 'error', text: expect.stringContaining('até 2 pessoas') as string }
			}
		});
	});

	it('desarquivar e reenviar: a recusa aparece no lugar do botão', async () => {
		const restore = serverEvent('/clientes/x', refuse('customers', 50));
		expect(refused(await customerActions.desarquivar(restore.event))).toMatchObject({
			place: 'cliente',
			notice: { kind: 'error', text: expect.stringContaining('50 clientes ativos') as string }
		});
		const resend = serverEvent('/membros', refuse('members', 2), { body: { id: RECORD_ID } });
		expect(refused(await memberActions.reenviar(resend.event))).toMatchObject({
			place: 'convites',
			notice: { kind: 'error', text: expect.stringContaining('até 2 pessoas') as string }
		});
	});

	it('gerar o link: a recusa vai para o alto da proposta', async () => {
		const { event } = serverEvent('/propostas/x', refuse('proposals', 10), {
			body: { revision: '2', budget_revision: '3', ...CONFIRMED }
		});
		expect(refused(await proposalActions.enviar(event))).toEqual({
			place: 'envio',
			refused: {
				text: 'O plano Grátis vai até 10 propostas por mês, e a empresa já enviou 10. A contagem recomeça no dia 1º, ou um Dono pode mudar de plano.'
			}
		});
	});
});
