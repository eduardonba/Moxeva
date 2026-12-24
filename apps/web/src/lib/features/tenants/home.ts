import type { components } from '#lib/api/schema.js';

type Account = components['schemas']['Account'];

/** Para onde levar quem entra: a última empresa aberta, a única que tem ou a escolha entre elas. */
export function homePath({
	tenants,
	last_tenant
}: Pick<Account, 'tenants' | 'last_tenant'>): string {
	const last = tenants.find(({ slug }) => slug === last_tenant);
	const only = tenants.length === 1 ? tenants[0] : undefined;
	const tenant = last ?? only;
	if (tenant) return `/t/${tenant.slug}`;
	return tenants.length ? '/empresas' : '/empresas/nova';
}
