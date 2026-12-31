/** O que a administração do Moxeva mostra: os motivos, as situações e as frases dos registros. */
import type { components } from '#lib/api/schema.js';
import { SHOWN_REASON, type SuspensionReason } from '#lib/features/tenants/suspension.js';

type Schemas = components['schemas'];

export type PlatformTenant = Schemas['PlatformTenant'];
export type PlatformAuditEntry = Schemas['PlatformAuditEntry'];

const upperFirst = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

export const REASON_LABEL: Record<SuspensionReason, string> = {
	abuse: SHOWN_REASON.abuse,
	security: SHOWN_REASON.security,
	court_order: 'pedido judicial',
	other: SHOWN_REASON.other
};
export const REASONS = Object.keys(REASON_LABEL) as SuspensionReason[];
export const REASON_OPTIONS = REASONS.map((value) => ({
	value,
	label: upperFirst(REASON_LABEL[value])
}));

export const STATE_OPTIONS = [
	{ value: 'active', label: 'Em uso' },
	{ value: 'suspended', label: 'Suspensa' }
] as const satisfies readonly { value: Schemas['TenantState']; label: string }[];

/** O que fez, com a empresa à parte: ela é um link. */
export function describeAction(entry: PlatformAuditEntry): string {
	const { person, plan_change: change, reason, previous_reason: previous } = entry;
	const whom = person ?? 'uma conta excluída';
	const why = reason ? ` (${REASON_LABEL[reason]})` : '';
	switch (entry.action) {
		case 'platform.admin_granted':
			return `deu o acesso de administração a ${whom}`;
		case 'platform.admin_revoked':
			return `tirou o acesso de administração de ${whom}`;
		case 'platform.login':
			return 'entrou na administração';
		case 'platform.login_failed':
			return 'errou a senha da administração';
		case 'platform.tenant_viewed':
			return 'abriu a página da empresa';
		case 'platform.plan_changed':
			return change ? `mudou o plano de ${change.from} para ${change.to}` : 'mudou o plano';
		case 'platform.tenant_suspended':
			return previous && reason
				? `mudou o motivo da suspensão de ${REASON_LABEL[previous]} para ${REASON_LABEL[reason]}`
				: `suspendeu a empresa${why}`;
		case 'platform.tenant_reactivated':
			return 'reativou a empresa';
		case null:
			return 'fez algo que esta versão não conhece';
	}
}
