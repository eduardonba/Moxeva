import type { components } from '#lib/api/schema.js';
import { formatDate } from '#lib/utils/format.js';

export type Suspension = NonNullable<components['schemas']['TenantDetails']['suspension']>;
export type SuspensionReason = components['schemas']['SuspensionReason'];

/** O que a empresa pode ler. O que falta aqui fica também fora do JavaScript que ela recebe. */
export const SHOWN_REASON = {
	abuse: 'uso indevido',
	security: 'segurança',
	other: 'outro motivo'
} as const satisfies Partial<Record<SuspensionReason, string>>;

/** O texto aprovado para o motivo que a empresa não vê. */
export const ASK_REASON = 'Para saber o motivo, fale com a equipe do Moxeva';

export const shownReason = (reason: SuspensionReason | null): string | undefined =>
	reason ? (SHOWN_REASON as Partial<Record<SuspensionReason, string>>)[reason] : undefined;

/** O que a empresa lê no topo de toda página dela. O motivo pode faltar: a API não conta todos. */
export function describeSuspension({ since, reason }: Suspension) {
	const shown = shownReason(reason);
	const why = shown ? `Motivo: ${shown}. ` : '';
	const contact = shown ? 'Para resolver, fale com a equipe do Moxeva' : ASK_REASON;
	return {
		title: `Esta empresa está suspensa desde ${formatDate(since)}.`,
		detail: `${why}Vocês continuam lendo e baixando tudo, mas não podem mudar nada, e os links de propostas não abrem. ${contact}.`
	};
}
