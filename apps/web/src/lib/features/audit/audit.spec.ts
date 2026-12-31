import { describe, expect, it } from 'vitest';
import {
	describeAudit,
	FIELD_LABEL,
	SENTENCES,
	type AuditEntry,
	type AuditField,
	type TenantAction
} from './audit.js';
import { auditEntry, TARGET_ID } from './audit.fixture.js';

const ACTIONS = Object.keys(SENTENCES) as TenantAction[];
type Kind = NonNullable<AuditEntry['target']>['kind'];
type Changes = NonNullable<Parameters<typeof auditEntry>[0]>;

/** O texto inteiro, com espaço comum no lugar do que o Intl põe depois de `R$`. */
const read = (entry: AuditEntry) =>
	describeAudit(entry, 'atelie-lume')
		.map(({ text }) => text)
		.join('')
		.replaceAll('\u00a0', ' ');

const say = (action: TenantAction, more: Changes = {}) => read(auditEntry({ action, ...more }));

const customer = { kind: 'customer', id: TARGET_ID, name: 'Padaria Sol' } as const;
const item = { kind: 'catalog_item', id: TARGET_ID, name: 'Pintura' } as const;
const budget = { kind: 'budget', id: TARGET_ID, number: 12 } as const;
const proposal = { kind: 'proposal', id: TARGET_ID, number: 12, version: 1 } as const;
const bia = { kind: 'person', name: 'Bia' } as const;

describe('describeAudit', () => {
	const everything: Changes['details'] = {
		fields: Object.keys(FIELD_LABEL) as AuditField[],
		number: 12,
		version: 2,
		copied_from: 7,
		replaced: 1,
		role: 'sales',
		permission: 'catalog.write',
		suspension_reason: 'abuse',
		reason_changed: true,
		decision: 'approved',
		amount: '74.03',
		invitations_revoked: 2,
		role_change: { from: 'sales', to: 'viewer' },
		name_change: { from: 'X', to: 'Y' },
		total_change: { from: '0.00', to: '74.03' },
		price_change: { from: '10.00', to: '12.00' },
		plan_change: { from: 'Equipe', to: 'Grátis' },
		starts_on: '2027-02-01'
	};
	const kinds: Kind[] = ['customer', 'catalog_item', 'budget', 'proposal', 'person'];

	it('toda ação tem frase, com todos os detalhes e com nenhum', () => {
		expect(ACTIONS).toHaveLength(46);
		for (const action of ACTIONS) {
			const phrases = [
				say(action),
				...kinds.map((kind) => say(action, { target: { kind } })),
				...kinds.map((kind) =>
					say(action, {
						target: { kind, id: TARGET_ID, name: 'Nome', number: 12, version: 2 },
						details: everything
					})
				)
			];
			for (const phrase of phrases) {
				expect(phrase).toMatch(
					action.startsWith('platform.') ? /^Moxeva [^ ].*[^.]\.$/ : /^Ana [^ ].*[^.]\.$/
				);
				expect(phrase).not.toMatch(/undefined|null|NaN|_| {2}|\[object/);
			}
		}
	});

	it.each<[string, TenantAction, Changes?]>([
		['Ana criou a empresa.', 'tenant.created'],
		[
			'Ana mudou o nome da empresa de "X" para "Y".',
			'tenant.updated',
			{ details: { name_change: { from: 'X', to: 'Y' } } }
		],
		[
			'Ana mudou telefone e endereço da empresa.',
			'tenant.profile_updated',
			{ details: { fields: ['phone', 'address'] } }
		],
		['Ana trocou a logo da empresa.', 'tenant.logo_updated'],
		['Ana removeu a logo da empresa.', 'tenant.logo_removed'],
		[
			'Ana trocou o plano da empresa de Grátis para Profissional.',
			'subscription.changed',
			{ details: { plan_change: { from: 'Grátis', to: 'Profissional' } } }
		],
		['Ana trocou o plano da empresa.', 'subscription.changed'],
		[
			'Moxeva mudou o plano da empresa de Grátis para Equipe.',
			'platform.plan_changed',
			{ details: { plan_change: { from: 'Grátis', to: 'Equipe' } } }
		],
		[
			'Moxeva suspendeu a empresa (uso indevido).',
			'platform.tenant_suspended',
			{ details: { suspension_reason: 'abuse' } }
		],
		// O motivo que a empresa não vê chega vazio.
		[
			'Moxeva suspendeu a empresa. Para saber o motivo, fale com a equipe do Moxeva.',
			'platform.tenant_suspended'
		],
		[
			'Moxeva mudou o motivo da suspensão da empresa para segurança.',
			'platform.tenant_suspended',
			{ details: { suspension_reason: 'security', reason_changed: true } }
		],
		[
			'Moxeva mudou o motivo da suspensão da empresa. Para saber o motivo, fale com a equipe do Moxeva.',
			'platform.tenant_suspended',
			{ details: { reason_changed: true } }
		],
		['Moxeva reativou a empresa.', 'platform.tenant_reactivated'],
		[
			'Ana marcou a troca do plano da empresa de Equipe para Grátis, a partir de 01/02/2027.',
			'subscription.change_scheduled',
			{ details: { plan_change: { from: 'Equipe', to: 'Grátis' }, starts_on: '2027-02-01' } }
		],
		[
			'Ana desistiu da troca do plano da empresa de Equipe para Grátis.',
			'subscription.change_canceled',
			{ details: { plan_change: { from: 'Equipe', to: 'Grátis' } } }
		],
		[
			'Ana tentou fazer algo sem permissão: mudar o catálogo.',
			'access.denied',
			{ details: { permission: 'catalog.write' } }
		],
		[
			'Ana convidou alguém para a função Vendas.',
			'invitation.created',
			{ details: { role: 'sales' } }
		],
		[
			'Ana reenviou um convite para a função Vendas.',
			'invitation.resent',
			{ details: { role: 'sales' } }
		],
		[
			'Ana cancelou um convite para a função Vendas.',
			'invitation.revoked',
			{ details: { role: 'sales' } }
		],
		[
			'Bia aceitou o convite e entrou na função Vendas.',
			'invitation.accepted',
			{ by: 'Bia', details: { role: 'sales' } }
		],
		[
			'Ana mudou a função de Bia de Vendas para Leitura.',
			'member.role_changed',
			{
				target: bia,
				details: { role_change: { from: 'sales', to: 'viewer' }, invitations_revoked: 0 }
			}
		],
		[
			'Ana mudou a função de Bia de Vendas para Leitura e cancelou 2 convites enviados por essa pessoa.',
			'member.role_changed',
			{
				target: bia,
				details: { role_change: { from: 'sales', to: 'viewer' }, invitations_revoked: 2 }
			}
		],
		[
			'Ana removeu Bia, da função Vendas.',
			'member.removed',
			{ target: bia, details: { role: 'sales', invitations_revoked: 0 } }
		],
		[
			'Ana removeu Bia, da função Vendas e cancelou 1 convite enviado por essa pessoa.',
			'member.removed',
			{ target: bia, details: { role: 'sales', invitations_revoked: 1 } }
		],
		['Bia saiu da empresa.', 'member.left', { by: 'Bia', target: bia }],
		['Ana cadastrou o cliente Padaria Sol.', 'customer.created', { target: customer }],
		[
			'Ana mudou telefone e endereço do cliente Padaria Sol.',
			'customer.updated',
			{ target: customer, details: { fields: ['phone', 'address'] } }
		],
		['Ana arquivou o cliente Padaria Sol.', 'customer.archived', { target: customer }],
		['Ana desarquivou o cliente Padaria Sol.', 'customer.restored', { target: customer }],
		['Ana excluiu um cliente.', 'customer.deleted', { target: { kind: 'customer' } }],
		[
			'Ana incluiu um contato no cliente Padaria Sol.',
			'customer.contact_added',
			{ target: customer }
		],
		[
			'Ana mudou cargo de um contato do cliente Padaria Sol.',
			'customer.contact_updated',
			{ target: customer, details: { fields: ['role'] } }
		],
		[
			'Ana removeu um contato do cliente Padaria Sol.',
			'customer.contact_removed',
			{ target: customer }
		],
		['Ana cadastrou o item Pintura.', 'catalog.created', { target: item }],
		[
			'Ana mudou preço do item Pintura, de R$ 10,00 para R$ 12,00.',
			'catalog.updated',
			{
				target: item,
				details: { fields: ['unit_price'], price_change: { from: '10.00', to: '12.00' } }
			}
		],
		['Ana arquivou o item Pintura.', 'catalog.archived', { target: item }],
		['Ana desarquivou o item Pintura.', 'catalog.restored', { target: item }],
		['Ana excluiu um item.', 'catalog.deleted', { target: { kind: 'catalog_item' } }],
		['Ana criou o orçamento nº 12.', 'budget.created', { target: budget }],
		[
			'Ana criou o orçamento nº 12 a partir do nº 7.',
			'budget.created',
			{ target: budget, details: { copied_from: 7 } }
		],
		[
			'Ana mudou itens e desconto do orçamento nº 12. Total de R$ 0,00 para R$ 74,03.',
			'budget.updated',
			{
				target: budget,
				details: { fields: ['items', 'discount'], total_change: { from: '0.00', to: '74.03' } }
			}
		],
		['Ana arquivou o orçamento nº 12.', 'budget.archived', { target: budget }],
		['Ana desarquivou o orçamento nº 12.', 'budget.restored', { target: budget }],
		[
			'Ana excluiu o orçamento nº 12, de R$ 74,03.',
			'budget.deleted',
			{ target: { kind: 'budget', number: 12 }, details: { amount: '74.03' } }
		],
		['Ana baixou o PDF do orçamento nº 12.', 'budget.exported', { target: budget }],
		['Ana criou a proposta nº 12.', 'proposal.created', { target: proposal }],
		[
			'Ana criou a proposta nº 12, versão 2.',
			'proposal.created',
			{ target: { ...proposal, version: 2 } }
		],
		[
			'Ana mudou validade e condições da proposta nº 12.',
			'proposal.updated',
			{ target: proposal, details: { fields: ['valid_until', 'terms'] } }
		],
		[
			'Ana excluiu o rascunho da proposta nº 12.',
			'proposal.deleted',
			{ target: { kind: 'proposal', number: 12, version: 1 } }
		],
		[
			'Ana gerou o link da proposta nº 12, de R$ 74,03.',
			'proposal.sent',
			{ target: proposal, details: { amount: '74.03' } }
		],
		[
			'Ana gerou o link da proposta nº 12, de R$ 74,03, no lugar da versão anterior.',
			'proposal.sent',
			{ target: proposal, details: { amount: '74.03', replaced: 1 } }
		],
		['Ana trocou o link da proposta nº 12.', 'proposal.link_replaced', { target: proposal }],
		['Ana cancelou a proposta nº 12.', 'proposal.canceled', { target: proposal }],
		[
			'Ana registrou a aprovação da proposta nº 12.',
			'proposal.answered',
			{ target: proposal, details: { decision: 'approved' } }
		],
		[
			'Ana registrou a recusa da proposta nº 12.',
			'proposal.answered',
			{ target: proposal, details: { decision: 'rejected' } }
		],
		['Ana baixou o PDF da proposta nº 12.', 'proposal.exported', { target: proposal }],
		// O que já foi excluído.
		[
			'Ana mudou telefone de um cliente que já foi excluído.',
			'customer.updated',
			{ target: { kind: 'customer' }, details: { fields: ['phone'] } }
		],
		[
			'Ana incluiu um contato num cliente que já foi excluído.',
			'customer.contact_added',
			{ target: { kind: 'customer' } }
		],
		[
			'Ana cadastrou um item que já foi excluído.',
			'catalog.created',
			{ target: { kind: 'catalog_item' } }
		],
		[
			'Ana mudou título de um orçamento que já foi excluído.',
			'budget.updated',
			{ target: { kind: 'budget' }, details: { fields: ['title'] } }
		],
		[
			'Ana mudou título de uma proposta que já foi excluída.',
			'proposal.updated',
			{ target: { kind: 'proposal' }, details: { fields: ['title'] } }
		],
		// O que não se sabe.
		[
			'Alguém que saiu mudou dados do cliente Padaria Sol.',
			'customer.updated',
			{ by: null, target: customer }
		],
		['Alguém saiu da empresa.', 'member.left', { by: null, target: { kind: 'person' } }],
		// O nome já termina em ponto.
		[
			'Ana cadastrou o cliente Sol Ltda.',
			'customer.created',
			{ target: { ...customer, name: 'Sol Ltda.' } }
		],
		['Ana removeu alguém que saiu.', 'member.removed', { target: { kind: 'person' } }]
	])('%s', (expected, action, more) => {
		expect(say(action, more)).toBe(expected);
	});

	it('uma ação que o site não conhece', () => {
		expect(read(auditEntry({ action: null }))).toBe('Outra ação.');
	});

	it('link só para o que existe', () => {
		const links = (action: TenantAction, target: Changes['target']) =>
			describeAudit(auditEntry({ action, target }), 'atelie-lume').filter(({ href }) => href);
		const HOME = '/t/atelie-lume';
		for (const [action, target, text, path] of [
			['customer.created', customer, 'Padaria Sol', 'clientes'],
			['catalog.created', item, 'Pintura', 'catalogo'],
			['budget.created', budget, 'orçamento nº 12', 'orcamentos'],
			['proposal.created', proposal, 'proposta nº 12', 'propostas']
		] as const) {
			expect(links(action, target)).toEqual([{ text, href: `${HOME}/${path}/${TARGET_ID}` }]);
			expect(links(action, { ...target, id: null })).toEqual([]);
		}
		expect(links('member.removed', bia)).toEqual([]);
	});
});
