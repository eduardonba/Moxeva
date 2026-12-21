import { describe, expect, it } from 'vitest';
import { activeNavHref, type NavSection } from './nav.js';

const icon = (() => null) as unknown as NavSection['items'][number]['icon'];
const nav: NavSection[] = [
	{ items: [{ label: 'Início', href: '/t/x', icon }] },
	{
		label: 'Comercial',
		items: [
			{ label: 'Clientes', href: '/t/x/clientes', icon },
			{ label: 'Propostas', href: '/t/x/propostas', icon }
		]
	}
];

describe('activeNavHref', () => {
	it.each([
		['/t/x', '/t/x'],
		['/t/x/clientes', '/t/x/clientes'],
		['/t/x/clientes/123', '/t/x/clientes'],
		['/t/x/clientes-antigos', '/t/x'],
		['/t/y', undefined]
	])('%s → %s', (path, expected) => {
		expect(activeNavHref(nav, path)).toBe(expected);
	});
});
