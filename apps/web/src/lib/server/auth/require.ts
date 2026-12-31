import { error } from '@sveltejs/kit';
import type { components } from '#lib/api/schema.js';
import { FORBIDDEN_MESSAGE, SUSPENDED_MESSAGE, UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import type { Account } from './session.js';

/**
 * Pessoa conectada, para as rotas de `(app)`. O hook já mandou entrar quem não tem sessão; se
 * ainda assim ela não está ativa, a API não respondeu. O erro sai daqui, e não do hook, para usar
 * a página de erro com a marca.
 */
export function requireMe(locals: App.Locals): Account {
	if (locals.session.kind !== 'active') error(503, UNAVAILABLE_MESSAGE);
	return locals.session.me;
}

type Tenant = Pick<components['schemas']['TenantDetails'], 'permissions' | 'suspension'>;

/** Barra a página de quem não pode usá-la, e diz se é pela função ou porque a empresa parou. */
export function requirePermission(tenant: Tenant, permission: Tenant['permissions'][number]): void {
	if (tenant.permissions.includes(permission)) return;
	error(403, tenant.suspension ? SUSPENDED_MESSAGE : FORBIDDEN_MESSAGE);
}
