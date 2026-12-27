/**
 * Pares de tokens que precisam de contraste mínimo, nos dois temas.
 * Fonte: tabela 4.4 de docs/specs/etapa-3-design-system.md. 4,5 para texto; 3 para gráfico.
 */
export type TokenPair = { fg: string; bg: string; min: 3 | 4.5; label: string };

const STATUSES = [
	'draft',
	'sent',
	'viewed',
	'approved',
	'rejected',
	'expired',
	'canceled'
] as const;
const CHARTS = [1, 2, 3, 4] as const;

export const TOKEN_PAIRS: readonly TokenPair[] = [
	{ fg: '--text', bg: '--surface', min: 4.5, label: 'texto principal na superfície' },
	{ fg: '--text', bg: '--bg', min: 4.5, label: 'texto principal no fundo' },
	{ fg: '--text-muted', bg: '--surface', min: 4.5, label: 'texto secundário na superfície' },
	{ fg: '--text-muted', bg: '--bg', min: 4.5, label: 'texto secundário no fundo' },
	{ fg: '--text-subtle', bg: '--surface', min: 4.5, label: 'metadado na superfície' },
	{ fg: '--text-subtle', bg: '--bg', min: 4.5, label: 'metadado no fundo' },
	{ fg: '--on-action', bg: '--action', min: 4.5, label: 'texto do botão principal' },
	{ fg: '--on-action', bg: '--action-hover', min: 4.5, label: 'texto do botão principal em hover' },
	{ fg: '--link', bg: '--surface', min: 4.5, label: 'link na superfície' },
	{ fg: '--link', bg: '--bg', min: 4.5, label: 'link no fundo' },
	{ fg: '--selected-fg', bg: '--selected-bg', min: 4.5, label: 'item selecionado' },
	{ fg: '--focus-ring', bg: '--surface', min: 3, label: 'anel de foco na superfície' },
	{ fg: '--focus-ring', bg: '--bg', min: 3, label: 'anel de foco no fundo' },
	{ fg: '--border-input', bg: '--surface', min: 3, label: 'borda de campo na superfície' },
	{ fg: '--on-danger', bg: '--danger', min: 4.5, label: 'texto do botão de perigo' },
	{ fg: '--danger-text', bg: '--danger-bg', min: 4.5, label: 'alerta de erro' },
	{ fg: '--danger-text', bg: '--surface', min: 4.5, label: 'mensagem de erro de campo' },
	{ fg: '--success-text', bg: '--success-bg', min: 4.5, label: 'alerta de sucesso' },
	{ fg: '--warning-text', bg: '--warning-bg', min: 4.5, label: 'alerta de aviso' },
	{ fg: '--info-text', bg: '--info-bg', min: 4.5, label: 'alerta informativo' },
	...STATUSES.map((s): TokenPair => ({
		fg: `--status-${s}`,
		bg: '--surface',
		min: 4.5,
		label: `status ${s}`
	})),
	...CHARTS.map((n): TokenPair => ({
		fg: `--chart-${n}`,
		bg: '--surface',
		min: 3,
		label: `série ${n} do gráfico`
	}))
];
