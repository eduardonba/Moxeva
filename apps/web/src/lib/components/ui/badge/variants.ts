const BASE =
	'inline-flex items-center gap-1 rounded-sm border px-1.5 py-0.5 text-xs font-medium whitespace-nowrap';

const VARIANTS = {
	neutral: 'border-line bg-surface text-fg-muted',
	info: 'border-transparent bg-info-bg text-info-fg',
	success: 'border-transparent bg-success-bg text-success-fg',
	warning: 'border-transparent bg-warning-bg text-warning-fg',
	danger: 'border-transparent bg-danger-bg text-danger-fg'
};

export type BadgeVariant = keyof typeof VARIANTS;

export function badgeVariants({ variant = 'neutral' }: { variant?: BadgeVariant } = {}): string {
	return `${BASE} ${VARIANTS[variant]}`;
}
