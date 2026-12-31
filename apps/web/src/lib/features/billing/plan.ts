import type { components } from '#lib/api/schema.js';
import { formatCount, formatDay, formatWhole } from '#lib/utils/format.js';

export type Plan = components['schemas']['Plan'];
export type Subscription = components['schemas']['Subscription'];

const people = (count: number) => formatCount(count, 'pessoa', 'pessoas');
const customers = (count: number) => formatCount(count, 'cliente ativo', 'clientes ativos');
const proposals = (count: number) => formatCount(count, 'proposta', 'propostas');

/** Hora de avisar: 80% do limite, ou mais. */
export const isNear = (used: number, max: number): boolean => used * 100 >= max * 80;

export type Level = 'ok' | 'near' | 'full' | 'over';

export function levelOf(used: number, max: number | null): Level {
	if (max === null) return 'ok';
	if (used > max) return 'over';
	if (used === max) return 'full';
	return isNear(used, max) ? 'near' : 'ok';
}

export interface UsageLine {
	/** Título da linha. */
	label: string;
	used: number;
	/** Vazio: sem limite. */
	max: number | null;
	text: string;
}

/** O plano e o uso. Sem o dia em que a contagem recomeça, ele não é dito. */
export type PlanUse = Pick<Subscription, 'plan' | 'usage'> & Partial<Subscription>;

/** Quanto do plano foi usado, com o que entra em cada conta. */
export function usageLines({ plan, usage, next_month }: PlanUse): UsageLine[] {
	const restart = next_month ? ` A contagem recomeça em ${formatDay(next_month)}.` : '';
	const max = plan.max_proposals_month;
	return [
		{
			label: 'Pessoas',
			used: usage.members,
			max: plan.max_members,
			text: `${formatWhole(usage.members)} de ${people(plan.max_members)}, contando os convites em aberto`
		},
		{
			label: 'Clientes',
			used: usage.customers,
			max: plan.max_customers,
			text: `${formatWhole(usage.customers)} de ${customers(plan.max_customers)}`
		},
		{
			label: 'Propostas',
			used: usage.proposals,
			max,
			text:
				max === null
					? `${proposals(usage.proposals)} neste mês. Sem limite.`
					: `${formatWhole(usage.proposals)} de ${proposals(max)} neste mês.${restart}`
		}
	];
}

/** Até onde o plano vai, numa linha. */
export const planLimits = (plan: Plan) => ({
	people: people(plan.max_members),
	customers: customers(plan.max_customers),
	proposals:
		plan.max_proposals_month === null
			? 'propostas sem limite'
			: `${proposals(plan.max_proposals_month)} por mês`
});

/**
 * O que a pessoa confere antes de descer de plano. As propostas ficam de fora: a contagem delas
 * recomeça no mesmo dia em que o plano muda.
 */
export function lowerQuestion({ usage, next_month }: Subscription, plan: Plan) {
	const day = formatDay(next_month);
	const { name } = plan;
	const over = [
		usage.members > plan.max_members &&
			`Ela tem ${people(usage.members)}, contando os convites em aberto, e o ${name} vai até ${plan.max_members}: ninguém sai e nada é apagado, mas não dará para convidar, e quem ainda não aceitou o convite pode ficar sem vaga.`,
		usage.customers > plan.max_customers &&
			`Ela tem ${customers(usage.customers)}, e o ${name} vai até ${formatWhole(plan.max_customers)}: nenhum é apagado, mas não dará para cadastrar.`
	].filter(Boolean);
	const limits = planLimits(plan);
	const consequence = over.length
		? over.join(' ')
		: `Ele vai até ${limits.people} e ${limits.customers}, com ${limits.proposals}. Nada é apagado.`;
	return {
		title: `Mudar para o ${name}?`,
		description: `Em ${day}, a empresa passa ao ${name}. ${consequence} Até lá, dá para desistir.`,
		confirmLabel: `Mudar em ${day}`,
		confirmVariant: 'primary'
	} as const;
}

/**
 * O que aconteceu com o pedido de troca. Sai da resposta, e não do botão: entre abrir a página e
 * apertar, outro Dono pode ter mudado o plano, e o que seria na hora fica para o dia 1º.
 */
export function describeChange({ plan, next }: Subscription, wanted: string): string {
	return next && next.plan === wanted
		? `Troca marcada: a empresa passa ao ${next.name} em ${formatDay(next.on)}.`
		: `A empresa está no plano ${plan.name}.`;
}

export type Resource = keyof Subscription['usage'];

/**
 * O aviso de onde se cria, a partir de 80% do limite. Não impede de tentar: entre abrir a tela e
 * enviar, uma vaga pode surgir.
 */
export function limitNotice({ plan, usage }: Subscription, resource: Resource): string | undefined {
	const max = {
		members: plan.max_members,
		customers: plan.max_customers,
		proposals: plan.max_proposals_month
	}[resource];
	if (max === null || !isNear(usage[resource], max)) return undefined;
	const left = max - usage[resource];
	if (left > 0) {
		const what = {
			members: `${formatCount(left, 'vaga', 'vagas')} para convidar`,
			customers: formatCount(left, 'cliente', 'clientes'),
			proposals: `${proposals(left)} neste mês`
		}[resource];
		return `${left === 1 ? 'Resta' : 'Restam'} ${what} no plano ${plan.name}.`;
	}
	const limit = {
		members: `${people(max)}, contando os convites em aberto,`,
		customers: customers(max),
		proposals: `${proposals(max)} por mês`
	}[resource];
	const where = left === 0 ? 'está no limite' : 'passou do limite';
	return `A empresa ${where} de ${limit} do plano ${plan.name}.`;
}
