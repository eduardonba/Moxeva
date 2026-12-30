import AddressBook from 'phosphor-svelte/lib/AddressBook';
import Gauge from 'phosphor-svelte/lib/Gauge';
import GearSix from 'phosphor-svelte/lib/GearSix';
import House from 'phosphor-svelte/lib/House';
import Package from 'phosphor-svelte/lib/Package';
import PaperPlaneTilt from 'phosphor-svelte/lib/PaperPlaneTilt';
import Receipt from 'phosphor-svelte/lib/Receipt';
import UsersThree from 'phosphor-svelte/lib/UsersThree';
import { resolve } from '$app/paths';
import type { components } from '#lib/api/schema.js';
import type { NavItem, NavSection } from '#lib/components/layout/nav.js';

type Tenant = Pick<components['schemas']['TenantDetails'], 'slug' | 'permissions'>;

/** Menu da empresa: só o que existe e a pessoa pode abrir. Quem barra o acesso é a API. */
export function tenantNav({ slug, permissions }: Tenant): NavSection[] {
	const items: NavItem[] = [
		{ label: 'Início', href: resolve('/(app)/t/[slug=slug]', { slug }), icon: House },
		{
			label: 'Clientes',
			href: resolve('/(app)/t/[slug=slug]/clientes', { slug }),
			icon: AddressBook
		},
		{ label: 'Catálogo', href: resolve('/(app)/t/[slug=slug]/catalogo', { slug }), icon: Package },
		{
			label: 'Orçamentos',
			href: resolve('/(app)/t/[slug=slug]/orcamentos', { slug }),
			icon: Receipt
		},
		{
			label: 'Propostas',
			href: resolve('/(app)/t/[slug=slug]/propostas', { slug }),
			icon: PaperPlaneTilt
		}
	];
	if (permissions.includes('members.read')) {
		items.push({
			label: 'Membros',
			href: resolve('/(app)/t/[slug=slug]/membros', { slug }),
			icon: UsersThree
		});
	}
	// Todos esbarram nos limites, e por isso todos veem quanto falta. Só o Dono troca o plano.
	items.push({
		label: 'Plano',
		href: resolve('/(app)/t/[slug=slug]/configuracoes/plano', { slug }),
		icon: Gauge
	});
	if (permissions.includes('tenant.update')) {
		items.push({
			label: 'Configurações',
			href: resolve('/(app)/t/[slug=slug]/configuracoes', { slug }),
			icon: GearSix
		});
	}
	return [{ items }];
}
