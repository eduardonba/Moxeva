import { describe, expect, it } from 'vitest';
import { activity } from './dashboard.fixture.js';
import {
	activityText,
	axisLabel,
	formatConversion,
	parsePeriod,
	periodHref,
	pointLabel
} from './dashboard.js';

describe('período do endereço', () => {
	it.each([
		['30d', '30d'],
		['90d', '90d'],
		['12m', '12m'],
		[null, '30d'],
		['', '30d'],
		['7d', '30d'],
		['toString', '30d']
	])('%s vira %s', (value, period) => {
		expect(parsePeriod(value)).toBe(period);
	});

	it('o padrão não aparece no endereço', () => {
		expect(periodHref('/t/lume', '30d')).toBe('/t/lume');
		expect(periodHref('/t/lume', '12m')).toBe('/t/lume?periodo=12m');
	});
});

describe('taxa de conversão', () => {
	it('vazia é um traço, e nunca 0%', () => {
		expect(formatConversion(null)).toBe('—');
		expect(formatConversion(0)).toBe('0%');
		expect(formatConversion(67)).toBe('67%');
	});
});

describe('nome de um ponto do gráfico', () => {
	it('diz se é um dia, uma semana ou um mês', () => {
		expect(pointLabel('2026-12-26', '30d')).toBe('26/12');
		expect(pointLabel('2026-12-21', '90d')).toBe('Semana de 21/12');
		expect(pointLabel('2026-12-01', '12m')).toBe('dez. 2026');
		expect(pointLabel('2026-05-01', '12m')).toBe('mai. 2026');
	});

	it('no eixo, a semana é só o dia em que começa', () => {
		expect(axisLabel('2026-12-21', '90d')).toBe('21/12');
		expect(axisLabel('2026-12-01', '12m')).toBe('dez. 2026');
	});
});

describe('texto de uma atividade', () => {
	it('resposta registrada pela empresa não parece do cliente', () => {
		expect(activityText(activity())).toBe('Ateliê Lume aprovou a proposta 12');
		expect(activityText(activity({ by_company: true }))).toBe(
			'Proposta 12 registrada como aprovada pela equipe'
		);
		expect(activityText(activity({ kind: 'rejected' }))).toBe('Ateliê Lume recusou a proposta 12');
		expect(activityText(activity({ kind: 'rejected', by_company: true }))).toBe(
			'Proposta 12 registrada como recusada pela equipe'
		);
	});

	it('o que não é resposta', () => {
		expect(activityText(activity({ kind: 'created', proposal_id: null }))).toBe(
			'Orçamento 12 criado para Ateliê Lume'
		);
		expect(activityText(activity({ kind: 'sent' }))).toBe('Proposta 12 enviada para Ateliê Lume');
		expect(activityText(activity({ kind: 'viewed' }))).toBe('Ateliê Lume abriu a proposta 12');
	});
});
