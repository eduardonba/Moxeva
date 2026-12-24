import { describe, expect, it } from 'vitest';
import { params } from './params.js';

const accepts = async (slug: string) => !(await params.slug['~standard'].validate(slug)).issues;

describe('endereço da empresa em /t/[slug]', () => {
	it.each(['abc', 'atelie-lume', 'a-1', '123', 'a'.repeat(50)])('aceita %j', async (slug) => {
		expect(await accepts(slug)).toBe(true);
	});

	// O que passa daqui vai para o caminho da chamada à API.
	it.each([
		'',
		'ab',
		'..',
		'../me',
		'a/b',
		'ATELIE',
		'ateliê',
		'a b',
		'-abc',
		'abc-',
		'a--b',
		'abc\n',
		'a'.repeat(51)
	])('recusa %j', async (slug) => {
		expect(await accepts(slug)).toBe(false);
	});
});
