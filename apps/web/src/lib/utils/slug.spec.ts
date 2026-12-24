import { describe, expect, it } from 'vitest';
import { isSlug } from './slug.js';

describe('isSlug', () => {
	it.each(['abc', 'atelie-lume', 'oficina-7k2p', 'a'.repeat(50)])('aceita %s', (value) => {
		expect(isSlug(value)).toBe(true);
	});

	it.each(['', 'ab', 'a'.repeat(51), 'Lume', 'a--b', '-lume', 'lume-', 'a/../b', 'ateliê'])(
		'recusa "%s"',
		(value) => {
			expect(isSlug(value)).toBe(false);
		}
	);
});
