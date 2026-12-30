/** Painel da empresa: o período no endereço e os textos da tela. */
import type { components } from '#lib/api/schema.js';

type Schemas = components['schemas'];

export type Dashboard = Schemas['Dashboard'];
export type Activity = Schemas['Activity'];
export type Point = Schemas['Point'];
export type Period = Schemas['Period'];

export const PERIODS = [
	{ value: '30d', label: '30 dias', step: 'dia' },
	{ value: '90d', label: '90 dias', step: 'semana' },
	{ value: '12m', label: '12 meses', step: 'mês' }
] as const satisfies readonly { value: Period; label: string; step: string }[];

const DEFAULT_PERIOD: Period = '30d';

/** O que falta ou não vale vira 30 dias: o endereço pode ter sido escrito à mão. */
export const parsePeriod = (value: string | null): Period =>
	PERIODS.find((period) => period.value === value)?.value ?? DEFAULT_PERIOD;

/** Endereço do Início num período. O padrão não aparece nele. */
export const periodHref = (address: string, period: Period): string =>
	period === DEFAULT_PERIOD ? address : `${address}?periodo=${period}`;

/** De quanto em quanto tempo o gráfico tem um ponto: "dia", "semana" ou "mês". */
export const stepName = (period: Period): string =>
	PERIODS.find(({ value }) => value === period)!.step;

// O dia não tem horário nem fuso: lido como UTC e escrito como UTC, não muda.
const monthName = new Intl.DateTimeFormat('pt-BR', { month: 'short', timeZone: 'UTC' });

/** Nome curto de um ponto, para o eixo. Ex.: "26/12", "21/12" (a semana) e "dez. 2026". */
export function axisLabel(day: string, period: Period): string {
	const [year, month, date] = day.split('-');
	return period === '12m' ? `${monthName.format(Date.parse(day))} ${year}` : `${date}/${month}`;
}

/** Nome completo de um ponto. Ex.: "26/12", "Semana de 21/12" e "dez. 2026". */
export const pointLabel = (day: string, period: Period): string =>
	(period === '90d' ? 'Semana de ' : '') + axisLabel(day, period);

/** Sem nenhum encerrado não há taxa, e 0% diria que tudo foi perdido. */
export const formatConversion = (percent: number | null): string =>
	percent === null ? '—' : `${percent}%`;

/** Uma resposta que a equipe registrou não pode parecer do cliente. */
export function activityText({ kind, number, customer, by_company }: Activity): string {
	switch (kind) {
		case 'created':
			return `Orçamento ${number} criado para ${customer}`;
		case 'sent':
			return `Proposta ${number} enviada para ${customer}`;
		case 'viewed':
			return `${customer} abriu a proposta ${number}`;
		case 'approved':
			return by_company
				? `Proposta ${number} registrada como aprovada pela equipe`
				: `${customer} aprovou a proposta ${number}`;
		case 'rejected':
			return by_company
				? `Proposta ${number} registrada como recusada pela equipe`
				: `${customer} recusou a proposta ${number}`;
	}
}
