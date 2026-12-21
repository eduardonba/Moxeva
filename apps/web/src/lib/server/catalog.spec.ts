import { describe, expect, it } from 'vitest';
import { isCatalogEnabled } from './catalog.js';

describe('isCatalogEnabled', () => {
	it.each([
		[false, undefined],
		[false, 'ENABLED'],
		[false, '1'],
		[false, '']
	])('desligado quando dev=%s e UI_CATALOG=%j', (isDev, value) => {
		expect(isCatalogEnabled(isDev, value)).toBe(false);
	});

	it.each([
		[true, undefined],
		[false, 'enabled']
	])('ligado quando dev=%s e UI_CATALOG=%j', (isDev, value) => {
		expect(isCatalogEnabled(isDev, value)).toBe(true);
	});
});
