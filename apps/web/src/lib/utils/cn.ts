import { clsx, type ClassValue } from 'clsx';
import { extendTailwindMerge } from 'tailwind-merge';

/**
 * Nomes de cor do tema do Moxeva (theme.css, --color-*). O tailwind-merge precisa
 * conhecê-los para saber que `text-fg-muted` é cor e `text-sm` é tamanho.
 * cn.spec.ts confere que esta lista acompanha theme.css.
 */
export const THEME_COLORS = [
	'bg',
	'surface',
	'surface-raised',
	'line',
	'line-input',
	'fg',
	'fg-muted',
	'fg-subtle',
	'action',
	'on-action',
	'action-hover',
	'link',
	'selected',
	'on-selected',
	'selected-marker',
	'focus',
	'danger',
	'on-danger',
	'danger-bg',
	'danger-fg',
	'success-bg',
	'success-fg',
	'warning-bg',
	'warning-fg',
	'info-bg',
	'info-fg',
	'status-draft',
	'status-sent',
	'status-viewed',
	'status-approved',
	'status-rejected',
	'status-expired',
	'status-canceled',
	'chart-1',
	'chart-2',
	'chart-3',
	'chart-4'
] as const;

const merge = extendTailwindMerge({
	extend: {
		theme: {
			color: [...THEME_COLORS],
			shadow: ['popover', 'modal']
		}
	}
});

/** Junta classes condicionais e resolve conflitos do Tailwind (a última vence). */
export function cn(...inputs: ClassValue[]): string {
	return merge(clsx(inputs));
}

/** Props de um componente que expõe o elemento raiz via `bind:ref` (padrão shadcn-svelte). */
export type WithElementRef<T, U extends HTMLElement = HTMLElement> = T & { ref?: U | null };
