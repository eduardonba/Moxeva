import CheckCircle from 'phosphor-svelte/lib/CheckCircle';
import Info from 'phosphor-svelte/lib/Info';
import Warning from 'phosphor-svelte/lib/Warning';
import WarningCircle from 'phosphor-svelte/lib/WarningCircle';

export type AlertVariant = 'info' | 'success' | 'warning' | 'danger';

/** Cores, ícone e papel ARIA de cada variante. Só "danger" interrompe o leitor de tela. */
export const ALERT_VARIANTS = {
	info: { class: 'bg-info-bg text-info-fg', icon: Info, role: 'status' },
	success: { class: 'bg-success-bg text-success-fg', icon: CheckCircle, role: 'status' },
	warning: { class: 'bg-warning-bg text-warning-fg', icon: Warning, role: 'status' },
	danger: { class: 'bg-danger-bg text-danger-fg', icon: WarningCircle, role: 'alert' }
} as const satisfies Record<AlertVariant, { class: string; icon: unknown; role: string }>;
