import { describe, expect, it } from 'vitest';
import { safeRedirect } from './redirect.js';

describe('safeRedirect', () => {
	it('aceita caminhos deste site', () => {
		expect(safeRedirect('/conta?a=1#b', '/inicio')).toBe('/conta?a=1#b');
		expect(safeRedirect('/', '/inicio')).toBe('/');
	});

	it.each([
		'//evil.com',
		'///evil.com',
		'/\\evil.com',
		'/.//evil.com',
		'/conta/..//evil.com',
		'https://evil.com',
		'javascript:alert(1)',
		decodeURIComponent('/%09/evil.com'),
		decodeURIComponent('/%0a/evil.com'),
		'conta',
		'',
		null,
		undefined
	])('recusa %j', (raw) => {
		expect(safeRedirect(raw, '/inicio')).toBe('/inicio');
	});
});
