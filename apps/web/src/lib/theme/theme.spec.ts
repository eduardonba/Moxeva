import { describe, expect, it } from 'vitest';
import { applyThemePlaceholder, parseTheme, themeCookie } from './theme.js';

describe('parseTheme', () => {
	it.each(['light', 'dark', 'system'] as const)('aceita %s', (value) => {
		expect(parseTheme(value)).toBe(value);
	});
	it.each(['DARK', '"><script>', '', ' dark', null, undefined])('trata %j como system', (value) => {
		expect(parseTheme(value)).toBe('system');
	});
});

describe('themeCookie', () => {
	it('marca Secure quando pedido', () => {
		expect(themeCookie('dark', true)).toBe(
			'moxeva-theme=dark; Path=/; Max-Age=31536000; SameSite=Lax; Secure'
		);
	});
	it('omite Secure em http local', () => {
		expect(themeCookie('dark', false)).toBe(
			'moxeva-theme=dark; Path=/; Max-Age=31536000; SameSite=Lax'
		);
	});
});

describe('applyThemePlaceholder', () => {
	const html = '<html lang="pt-BR" data-theme="%moxeva.theme%">';
	it('escreve o tema do cookie', () => {
		expect(applyThemePlaceholder(html, 'dark')).toBe('<html lang="pt-BR" data-theme="dark">');
	});
	it('nunca escreve um valor fora da lista', () => {
		expect(applyThemePlaceholder(html, '"><x>')).toBe('<html lang="pt-BR" data-theme="system">');
	});
	it('usa system sem cookie', () => {
		expect(applyThemePlaceholder(html, undefined)).toBe('<html lang="pt-BR" data-theme="system">');
	});
});
