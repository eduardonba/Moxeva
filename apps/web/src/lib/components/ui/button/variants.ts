/** Variantes do botão, fora do .svelte para outros componentes reaproveitarem (ex.: Pagination). */
import { tv, type VariantProps } from 'tailwind-variants';

export const buttonVariants = tv({
	base: 'inline-flex shrink-0 items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-colors duration-(--duration-fast) disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50',
	variants: {
		variant: {
			primary: 'bg-action text-on-action hover:bg-action-hover',
			secondary: 'border border-line-input bg-surface text-fg hover:bg-selected',
			ghost: 'text-fg hover:bg-selected',
			danger: 'bg-danger text-on-danger hover:opacity-90'
		},
		size: {
			sm: 'h-8 px-3',
			md: 'h-9 px-4',
			icon: 'size-9'
		}
	},
	defaultVariants: { variant: 'secondary', size: 'md' }
});

export type ButtonVariant = VariantProps<typeof buttonVariants>['variant'];
export type ButtonSize = VariantProps<typeof buttonVariants>['size'];
