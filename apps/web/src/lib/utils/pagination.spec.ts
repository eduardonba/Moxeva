import { describe, expect, it } from 'vitest';
import { getPageItems } from './pagination.js';

describe('getPageItems', () => {
	it.each([
		[1, 1, [1]],
		[1, 5, [1, 2, 3, 4, 5]],
		[1, 7, [1, 2, 3, 4, 5, 6, 7]],
		[1, 10, [1, 2, 3, 4, 5, 'ellipsis', 10]],
		[4, 10, [1, 2, 3, 4, 5, 'ellipsis', 10]],
		[5, 10, [1, 'ellipsis', 4, 5, 6, 'ellipsis', 10]],
		[7, 10, [1, 'ellipsis', 6, 7, 8, 9, 10]],
		[10, 10, [1, 'ellipsis', 6, 7, 8, 9, 10]]
	] as const)('(%i, %i) → %j', (current, total, expected) => {
		expect(getPageItems(current, total)).toEqual(expected);
	});

	it('nunca passa de 7 itens e sempre tem a primeira e a última', () => {
		for (let total = 1; total <= 30; total++) {
			for (let current = 1; current <= total; current++) {
				const items = getPageItems(current, total);
				expect(items.length).toBeLessThanOrEqual(7);
				expect(items[0]).toBe(1);
				expect(items.at(-1)).toBe(total);
				expect(items).toContain(current);
			}
		}
	});

	it.each([
		[0, 10],
		[11, 10],
		[1, 0],
		[1.5, 10]
	])('(%s, %s) lança RangeError', (current, total) => {
		expect(() => getPageItems(current, total)).toThrow(RangeError);
	});
});
