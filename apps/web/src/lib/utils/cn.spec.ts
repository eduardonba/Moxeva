import { describe, expect, it } from 'vitest';
import { cn } from './cn.js';

describe('cn', () => {
	it('a última cor do Moxeva vence', () => {
		expect(cn('bg-surface', 'bg-action')).toBe('bg-action');
	});
	it('ignora valores vazios e resolve conflito de espaçamento', () => {
		expect(cn('px-2', undefined, 'px-4')).toBe('px-4');
	});
	it('não confunde cor do texto com tamanho do texto', () => {
		expect(cn('text-sm', 'text-fg-muted')).toBe('text-sm text-fg-muted');
	});
	it('não confunde cor da borda com largura da borda', () => {
		expect(cn('border', 'border-line-input')).toBe('border border-line-input');
	});
});

describe('THEME_COLORS', () => {
	it('acompanha as cores declaradas em theme.css', async () => {
		const { readFileSync } = await import('node:fs');
		const css = readFileSync(new URL('../styles/theme.css', import.meta.url), 'utf8');
		const declared = [...css.matchAll(/--color-([\w-]+):\s*var/g)].map((m) => m[1]);
		const { THEME_COLORS } = await import('./cn.js');
		expect([...THEME_COLORS].sort()).toEqual(declared.sort());
	});
});
