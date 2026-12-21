import type { IconComponent } from '#lib/components/ui/icon/index.js';

export type NavItem = { label: string; href: string; icon: IconComponent };
export type NavSection = { label?: string; items: NavItem[] };

const matches = (href: string, currentPath: string) =>
	currentPath === href || currentPath.startsWith(`${href}/`);

/**
 * href do item ativo: o que casa com a página atual (ela mesma ou uma página de dentro)
 * e é o mais específico. Em "/t/x/clientes/123", "Clientes" (/t/x/clientes) vence "Início" (/t/x).
 */
export function activeNavHref(nav: NavSection[], currentPath: string): string | undefined {
	return nav
		.flatMap((section) => section.items.map((item) => item.href))
		.filter((href) => matches(href, currentPath))
		.sort((a, b) => b.length - a.length)[0];
}
