/** As frases da auditoria. Cada ação e cada campo do contrato precisa de um texto aqui. */
import { resolve } from '$app/paths';
import type { components } from '#lib/api/schema.js';
import { ROLE_LABEL } from '#lib/features/tenants/roles.js';
import { ASK_REASON, shownReason } from '#lib/features/tenants/suspension.js';
import { formatCurrency, formatDay } from '#lib/utils/format.js';

type Schemas = components['schemas'];

export type AuditPage = Schemas['AuditPage'];
export type AuditEntry = Schemas['AuditEntry'];
export type AuditField = Schemas['AuditField'];
export type AuditPerson = Schemas['AuditPerson'];
export type Subject = Schemas['Subject'];
export type TenantAction = Schemas['TenantAction'];

/** Um pedaço do texto. Com `href`, é o link para o registro. */
export interface Part {
	text: string;
	href?: string;
}
export type Phrase = Part[];

export const SUBJECTS = [
	{ value: 'company', label: 'Empresa' },
	{ value: 'team', label: 'Equipe' },
	{ value: 'customers', label: 'Clientes' },
	{ value: 'catalog', label: 'Catálogo' },
	{ value: 'budgets', label: 'Orçamentos' },
	{ value: 'proposals', label: 'Propostas' }
] as const satisfies readonly { value: Subject; label: string }[];

export const FIELD_LABEL: Record<AuditField, string> = {
	name: 'nome',
	legal_name: 'razão social',
	kind: 'tipo',
	document: 'CPF ou CNPJ',
	email: 'e-mail',
	phone: 'telefone',
	address: 'endereço',
	notes: 'observações',
	role: 'cargo',
	code: 'código',
	description: 'descrição',
	unit: 'unidade',
	unit_price: 'preço',
	customer: 'cliente',
	title: 'título',
	valid_until: 'validade',
	items: 'itens',
	discount: 'desconto',
	intro: 'apresentação',
	terms: 'condições',
	proposal_terms: 'condições padrão'
};

/** O que a pessoa tentou fazer quando a permissão faltou. */
const ATTEMPT: Record<Schemas['Permission'], string> = {
	'tenant.update': 'mudar os dados da empresa',
	'members.read': 'ver os membros',
	'members.manage': 'cuidar dos membros',
	'owners.manage': 'cuidar dos Donos',
	'customers.write': 'mudar os clientes',
	'catalog.write': 'mudar o catálogo',
	'budgets.write': 'mudar os orçamentos',
	'proposals.write': 'mudar as propostas',
	'audit.read': 'ver a auditoria',
	'billing.manage': 'trocar o plano'
};

const list = new Intl.ListFormat('pt-BR');

/** "telefone e endereço", ou "dados" quando não se sabe quais. */
const changedFields = ({ details }: AuditEntry): string =>
	details.fields.length ? list.format(details.fields.map((field) => FIELD_LABEL[field])) : 'dados';

type Word = 'o' | 'do' | 'no';
const GONE: Record<Word, string> = { o: 'um', do: 'de um', no: 'num' };
const FEMININE: Record<Word, string> = { o: 'a', do: 'da', no: 'na' };

type Line = (string | Part)[];

const customer = (word: Word, { target }: AuditEntry, slug: string): Line =>
	target?.id && target.name
		? [
				`${word} cliente `,
				{
					text: target.name,
					href: resolve('/(app)/t/[slug=slug]/clientes/[id=uuid]', { slug, id: target.id })
				}
			]
		: [`${GONE[word]} cliente que já foi excluído`];

const item = (word: Word, { target }: AuditEntry, slug: string): Line =>
	target?.id && target.name
		? [
				`${word} item `,
				{
					text: target.name,
					href: resolve('/(app)/t/[slug=slug]/catalogo/[id=uuid]', { slug, id: target.id })
				}
			]
		: [`${GONE[word]} item que já foi excluído`];

/** Excluído, o número que a auditoria guardou continua, sem o link. */
const budget = (word: Word, { target }: AuditEntry, slug: string): Line =>
	target?.number
		? [
				`${word} `,
				{
					text: `orçamento nº ${target.number}`,
					href: target.id
						? resolve('/(app)/t/[slug=slug]/orcamentos/[id=uuid]', { slug, id: target.id })
						: undefined
				}
			]
		: [`${GONE[word]} orçamento que já foi excluído`];

const proposal = (word: Word, { target }: AuditEntry, slug: string): Line =>
	target?.number
		? [
				`${FEMININE[word]} `,
				{
					text: `proposta nº ${target.number}`,
					href: target.id
						? resolve('/(app)/t/[slug=slug]/propostas/[id=uuid]', { slug, id: target.id })
						: undefined
				}
			]
		: [`${GONE[word]}a proposta que já foi excluída`];

const GONE_PERSON = 'alguém que saiu';
const person = ({ target }: AuditEntry): string => target?.name ?? GONE_PERSON;

const forRole = ({ details }: AuditEntry): string =>
	details.role ? ` para a função ${ROLE_LABEL[details.role]}` : '';

function revoked({ details: { invitations_revoked: count } }: AuditEntry): string {
	if (!count) return '';
	return count === 1
		? ' e cancelou 1 convite enviado por essa pessoa'
		: ` e cancelou ${count} convites enviados por essa pessoa`;
}

const amount = ({ details }: AuditEntry): string =>
	details.amount ? `, de ${formatCurrency(details.amount)}` : '';

const planChange = ({ details: { plan_change: plan } }: AuditEntry): string =>
	plan ? ` de ${plan.from} para ${plan.to}` : '';

const ANSWER: Record<Schemas['Decision'], string> = {
	approved: 'a aprovação',
	rejected: 'a recusa'
};

/** O que vem depois de quem fez. O ponto final entra sozinho. */
export const SENTENCES: Record<TenantAction, (entry: AuditEntry, slug: string) => Line> = {
	'tenant.created': () => ['criou a empresa'],
	'tenant.updated': ({ details: { name_change: name } }) => [
		'mudou o nome da empresa',
		name ? ` de "${name.from}" para "${name.to}"` : ''
	],
	'tenant.profile_updated': (entry) => [`mudou ${changedFields(entry)} da empresa`],
	'tenant.logo_updated': () => ['trocou a logo da empresa'],
	'tenant.logo_removed': () => ['removeu a logo da empresa'],
	'subscription.changed': (entry) => ['trocou o plano da empresa', planChange(entry)],
	'subscription.change_scheduled': (entry) => {
		const { starts_on: start } = entry.details;
		return [
			'marcou a troca do plano da empresa',
			planChange(entry),
			start ? `, a partir de ${formatDay(start)}` : ''
		];
	},
	'subscription.change_canceled': (entry) => [
		'desistiu da troca do plano da empresa',
		planChange(entry)
	],
	'platform.plan_changed': (entry) => ['mudou o plano da empresa', planChange(entry)],
	'platform.tenant_suspended': ({ details: { suspension_reason, reason_changed: changed } }) => {
		const reason = shownReason(suspension_reason);
		const what = changed ? 'mudou o motivo da suspensão da empresa' : 'suspendeu a empresa';
		if (!reason) return [`${what}. ${ASK_REASON}`];
		return [what, changed ? ` para ${reason}` : ` (${reason})`];
	},
	'platform.tenant_reactivated': () => ['reativou a empresa'],
	'access.denied': ({ details: { permission } }) => [
		'tentou fazer algo sem permissão',
		permission ? `: ${ATTEMPT[permission]}` : ''
	],
	'invitation.created': (entry) => [`convidou alguém${forRole(entry)}`],
	'invitation.resent': (entry) => [`reenviou um convite${forRole(entry)}`],
	'invitation.revoked': (entry) => [`cancelou um convite${forRole(entry)}`],
	'invitation.accepted': ({ details: { role } }) => [
		'aceitou o convite',
		role ? ` e entrou na função ${ROLE_LABEL[role]}` : ''
	],
	'member.role_changed': (entry) => {
		const { role_change: role } = entry.details;
		return [
			`mudou a função de ${person(entry)}`,
			role ? ` de ${ROLE_LABEL[role.from]} para ${ROLE_LABEL[role.to]}` : '',
			revoked(entry)
		];
	},
	'member.removed': (entry) => {
		const { role } = entry.details;
		return [
			`removeu ${person(entry)}`,
			role ? `, da função ${ROLE_LABEL[role]}` : '',
			revoked(entry)
		];
	},
	'member.left': () => ['saiu da empresa'],
	'customer.created': (entry, slug) => ['cadastrou ', ...customer('o', entry, slug)],
	'customer.updated': (entry, slug) => [
		`mudou ${changedFields(entry)} `,
		...customer('do', entry, slug)
	],
	'customer.archived': (entry, slug) => ['arquivou ', ...customer('o', entry, slug)],
	'customer.restored': (entry, slug) => ['desarquivou ', ...customer('o', entry, slug)],
	'customer.deleted': () => ['excluiu um cliente'],
	'customer.contact_added': (entry, slug) => [
		'incluiu um contato ',
		...customer('no', entry, slug)
	],
	'customer.contact_updated': (entry, slug) => [
		`mudou ${changedFields(entry)} de um contato `,
		...customer('do', entry, slug)
	],
	'customer.contact_removed': (entry, slug) => [
		'removeu um contato ',
		...customer('do', entry, slug)
	],
	'catalog.created': (entry, slug) => ['cadastrou ', ...item('o', entry, slug)],
	'catalog.updated': (entry, slug) => {
		const { price_change: price } = entry.details;
		return [
			`mudou ${changedFields(entry)} `,
			...item('do', entry, slug),
			price ? `, de ${formatCurrency(price.from)} para ${formatCurrency(price.to)}` : ''
		];
	},
	'catalog.archived': (entry, slug) => ['arquivou ', ...item('o', entry, slug)],
	'catalog.restored': (entry, slug) => ['desarquivou ', ...item('o', entry, slug)],
	'catalog.deleted': () => ['excluiu um item'],
	'budget.created': (entry, slug) => {
		const { copied_from: original } = entry.details;
		return ['criou ', ...budget('o', entry, slug), original ? ` a partir do nº ${original}` : ''];
	},
	'budget.updated': (entry, slug) => {
		const { total_change: total } = entry.details;
		return [
			`mudou ${changedFields(entry)} `,
			...budget('do', entry, slug),
			total ? `. Total de ${formatCurrency(total.from)} para ${formatCurrency(total.to)}` : ''
		];
	},
	'budget.archived': (entry, slug) => ['arquivou ', ...budget('o', entry, slug)],
	'budget.restored': (entry, slug) => ['desarquivou ', ...budget('o', entry, slug)],
	'budget.deleted': (entry, slug) => [
		'excluiu ',
		...(entry.target?.number ? budget('o', entry, slug) : ['um orçamento']),
		amount(entry)
	],
	'budget.exported': (entry, slug) => ['baixou o PDF ', ...budget('do', entry, slug)],
	'proposal.created': (entry, slug) => {
		const version = entry.target?.version ?? 1;
		return ['criou ', ...proposal('o', entry, slug), version > 1 ? `, versão ${version}` : ''];
	},
	'proposal.updated': (entry, slug) => [
		`mudou ${changedFields(entry)} `,
		...proposal('do', entry, slug)
	],
	'proposal.deleted': (entry, slug) => [
		'excluiu o rascunho ',
		...(entry.target?.number ? proposal('do', entry, slug) : ['de uma proposta'])
	],
	'proposal.sent': (entry, slug) => [
		'gerou o link ',
		...proposal('do', entry, slug),
		amount(entry),
		entry.details.replaced ? ', no lugar da versão anterior' : ''
	],
	'proposal.link_replaced': (entry, slug) => ['trocou o link ', ...proposal('do', entry, slug)],
	'proposal.canceled': (entry, slug) => ['cancelou ', ...proposal('o', entry, slug)],
	'proposal.answered': (entry, slug) => {
		const { decision } = entry.details;
		return [
			`registrou ${decision ? ANSWER[decision] : 'a resposta'} `,
			...proposal('do', entry, slug)
		];
	},
	'proposal.exported': (entry, slug) => ['baixou o PDF ', ...proposal('do', entry, slug)]
};

/** O registro como a pessoa lê, em pedaços: o nome do que ainda existe é o link para ele. */
export function describeAudit(entry: AuditEntry, slug: string): Phrase {
	if (!entry.action) return [{ text: 'Outra ação.' }];
	// "Alguém que saiu saiu da empresa" não se lê.
	const nobody = entry.action === 'member.left' ? 'Alguém' : 'Alguém que saiu';
	// Quem foi, a empresa não fica sabendo: a API nem manda.
	const by = entry.action.startsWith('platform.') ? 'Moxeva' : (entry.by ?? nobody);
	const line = [`${by} `, ...SENTENCES[entry.action](entry, slug)];
	const phrase = line.reduce<Phrase>((phrase, part) => {
		const next = typeof part === 'string' ? { text: part } : part;
		const last = phrase.at(-1);
		// Texto seguido vira um pedaço só.
		if (last && !last.href && !next.href) last.text += next.text;
		else if (next.text) phrase.push({ ...next });
		return phrase;
	}, []);
	// Um nome como "Sol Ltda." já traz o ponto.
	const last = phrase.at(-1);
	if (last && !last.text.endsWith('.')) {
		if (last.href) phrase.push({ text: '.' });
		else last.text += '.';
	}
	return phrase;
}
