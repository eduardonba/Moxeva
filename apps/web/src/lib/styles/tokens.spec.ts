import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { contrastRatio, parseColor } from './color.js';
import { TOKEN_PAIRS } from './token-pairs.js';
import { readTokens, resolveToken } from './tokens-parser.js';

const tokensCss = readFileSync(new URL('./tokens.css', import.meta.url), 'utf8');

describe('readTokens e resolveToken', () => {
	const css = `
		:root {
			--a: oklch(50% 0.1 250);
			--b: var(--a);
			--c: light-dark(var(--b), #000000);
			--loop1: var(--loop2);
			--loop2: var(--loop1);
		}
		@media (prefers-reduced-motion: reduce) { :root { --a: #ffffff; } }
	`;
	const tokens = readTokens(css);

	it('lê só as declarações de :root fora de @media', () => {
		expect(tokens.get('--a')).toBe('oklch(50% 0.1 250)');
	});
	it('segue var() até o valor final', () => {
		expect(resolveToken(tokens, '--b', 'light')).toBe('oklch(50% 0.1 250)');
	});
	it('escolhe o ramo de light-dark() conforme o tema', () => {
		expect(resolveToken(tokens, '--c', 'light')).toBe('oklch(50% 0.1 250)');
		expect(resolveToken(tokens, '--c', 'dark')).toBe('#000000');
	});
	it('lança erro em ciclo e em token inexistente', () => {
		expect(() => resolveToken(tokens, '--loop1', 'light')).toThrow();
		expect(() => resolveToken(tokens, '--nao-existe', 'light')).toThrow();
	});
});

describe('contraste dos tokens (tokens.css)', () => {
	const tokens = readTokens(tokensCss);
	const cases = TOKEN_PAIRS.flatMap((pair) =>
		(['light', 'dark'] as const).map((scheme) => ({ ...pair, scheme }))
	);

	it.each(cases)('$scheme: $label ($fg sobre $bg) ≥ $min', ({ fg, bg, min, scheme }) => {
		const ratio = contrastRatio(
			parseColor(resolveToken(tokens, fg, scheme)),
			parseColor(resolveToken(tokens, bg, scheme))
		);
		expect(ratio).toBeGreaterThanOrEqual(min);
	});
});

describe('movimento reduzido', () => {
	it('zera as durações com prefers-reduced-motion: reduce', () => {
		const block = /@media\s*\(prefers-reduced-motion:\s*reduce\)\s*\{([\s\S]*?)\}\s*\}/.exec(
			tokensCss
		)?.[1];
		expect(block).toBeDefined();
		expect(block).toMatch(/--duration-fast:\s*0ms/);
		expect(block).toMatch(/--duration-base:\s*0ms/);
	});
});
