import type { components } from '#lib/api/schema.js';
import { formatDate } from '#lib/utils/format.js';

export type Suspension = NonNullable<components['schemas']['TenantDetails']['suspension']>;
export type SuspensionReason = components['schemas']['SuspensionReason'];

export const REASON_LABEL: Record<SuspensionReason, string> = {
	abuse: 'uso indevido',
	security: 'segurança',
	court_order: 'pedido judicial',
	other: 'outro motivo'
};

/** O que a empresa lê no topo de toda página dela. O motivo pode faltar: a API não conta todos. */
export const describeSuspension = ({ since, reason }: Suspension) => ({
	title: `Esta empresa está suspensa desde ${formatDate(since)}.`,
	detail: `${reason ? `Motivo: ${REASON_LABEL[reason]}. ` : ''}Vocês continuam lendo e baixando tudo, mas não podem mudar nada, e os links de propostas não abrem. Para resolver, fale com a equipe do Moxeva.`
});
