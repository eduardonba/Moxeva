import { tv, type VariantProps } from 'tailwind-variants';

export const badgeVariants = tv({
	base: 'inline-flex items-center gap-1 rounded-sm border px-1.5 py-0.5 text-xs font-medium whitespace-nowrap',
	variants: {
		variant: {
			neutral: 'border-line bg-surface text-fg-muted',
			info: 'border-transparent bg-info-bg text-info-fg',
			success: 'border-transparent bg-success-bg text-success-fg',
			warning: 'border-transparent bg-warning-bg text-warning-fg',
			danger: 'border-transparent bg-danger-bg text-danger-fg'
		}
	},
	defaultVariants: { variant: 'neutral' }
});

export type BadgeVariant = VariantProps<typeof badgeVariants>['variant'];
