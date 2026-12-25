import { readdirSync, readFileSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const SRC = fileURLToPath(new URL('../..', import.meta.url));

const EXCLUDED = [
	/^lib[\\/]styles[\\/]tokens\.css$/,
	// O conversor de cores precisa citar os formatos (oklch, #rgb) que ele lê.
	/^lib[\\/]styles[\\/]color\.ts$/,
	/^lib[\\/]assets[\\/]/,
	/\.spec\.ts$/,
	/^lib[\\/]api[\\/]schema\.d\.ts$/
];

const RULES: { name: string; pattern: RegExp }[] = [
	{ name: 'cor literal (use um token)', pattern: /#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(|oklch\(/i },
	{
		name: 'paleta padrão do Tailwind (use um token)',
		pattern:
			/(?<![\w-])(?:bg|text|border|ring|fill|stroke|outline|divide|from|to|via|shadow|decoration|caret|accent)-(?:slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-\d{2,3}\b/
	},
	{
		name: 'token padrão do shadcn (use os nomes do Moxeva)',
		pattern:
			/(?<![\w-])(?:bg|text|border|ring)-(?:primary|secondary|destructive|muted|muted-foreground|accent|accent-foreground|popover|popover-foreground|card|card-foreground|background|foreground|input|ring)\b/
	},
	{ name: 'variante dark: (o tema escuro vem dos tokens)', pattern: /\bdark:/ }
];

function listFiles(dir: string): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
		const path = join(dir, entry.name);
		if (entry.isDirectory()) return listFiles(path);
		return /\.(svelte|ts|css)$/.test(entry.name) ? [path] : [];
	});
}

describe('estilos sem valores soltos', () => {
	// Lidos uma vez só, para todas as regras: num disco lento, reler estoura o tempo do teste.
	const files = listFiles(SRC)
		.map((path) => ({ path, rel: relative(SRC, path) }))
		.filter(({ rel }) => !EXCLUDED.some((pattern) => pattern.test(rel)))
		.map(({ path, rel }) => ({ rel, lines: readFileSync(path, 'utf8').split('\n') }));

	it.each(RULES)('nenhum arquivo usa $name', ({ pattern }) => {
		const offenders = files.flatMap(({ rel, lines }) =>
			lines.flatMap((line, i) =>
				pattern.test(line) ? [`${rel.split(sep).join('/')}:${i + 1}: ${line.trim()}`] : []
			)
		);
		expect(offenders).toEqual([]);
	});
});
