import { REASONS } from '#lib/features/platform/platform.js';
import type { SuspensionReason } from '#lib/features/tenants/suspension.js';
import { z } from './zod.js';

export type SuspensionData = { reason: SuspensionReason | ''; address: string };

/** Suspender, ou mudar o motivo. Digitar o endereço evita suspender a empresa errada. */
export const suspensionSchema = (slug: string) =>
	z.object({
		// Começa vazio: quem não escolheu não suspende por um motivo que não é o certo.
		reason: z._default(
			z.enum(['', ...REASONS]).check(z.refine((value) => value !== '', 'Escolha o motivo.')),
			''
		),
		address: z._default(
			z.string().check(z.refine((value) => value.trim() === slug, `Digite ${slug}.`)),
			''
		)
	});
