/**
 * Leitura mínima de tokens.css para os testes de contraste.
 * Entende declarações `--nome: valor;` em `:root` (fora de @media), `var(--x)` e
 * `light-dark(claro, escuro)`. Não é um parser CSS geral.
 */

export type ColorScheme = 'light' | 'dark';

/** Remove comentários e devolve o CSS com o conteúdo de cada @media apagado. */
function topLevelOnly(css: string): string {
	const text = css.replace(/\/\*[\s\S]*?\*\//g, '');
	let out = '';
	let i = 0;
	while (i < text.length) {
		if (text.startsWith('@media', i)) {
			const open = text.indexOf('{', i);
			let depth = 1;
			let j = open + 1;
			while (j < text.length && depth > 0) {
				if (text[j] === '{') depth++;
				else if (text[j] === '}') depth--;
				j++;
			}
			i = j;
			continue;
		}
		out += text[i];
		i++;
	}
	return out;
}

/** Lê as declarações de custom properties dos blocos `:root` de nível superior. */
export function readTokens(css: string): Map<string, string> {
	const tokens = new Map<string, string>();
	for (const block of topLevelOnly(css).matchAll(/:root\s*\{([^}]*)\}/g)) {
		for (const decl of block[1].matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)) {
			tokens.set(decl[1], decl[2].trim());
		}
	}
	return tokens;
}

/** Divide `a, b` na vírgula de nível superior (ignora vírgulas dentro de parênteses). */
function splitTopLevelComma(args: string): [string, string] {
	let depth = 0;
	for (let i = 0; i < args.length; i++) {
		if (args[i] === '(') depth++;
		else if (args[i] === ')') depth--;
		else if (args[i] === ',' && depth === 0) {
			return [args.slice(0, i).trim(), args.slice(i + 1).trim()];
		}
	}
	throw new Error(`light-dark() precisa de dois argumentos: ${args}`);
}

function resolveValue(
	tokens: Map<string, string>,
	value: string,
	scheme: ColorScheme,
	seen: Set<string>
): string {
	const lightDark = /^light-dark\(([\s\S]*)\)$/.exec(value);
	if (lightDark) {
		const [light, dark] = splitTopLevelComma(lightDark[1]);
		return resolveValue(tokens, scheme === 'light' ? light : dark, scheme, seen);
	}
	const reference = /^var\((--[\w-]+)\)$/.exec(value);
	if (reference) return resolveName(tokens, reference[1], scheme, seen);
	return value;
}

function resolveName(
	tokens: Map<string, string>,
	name: string,
	scheme: ColorScheme,
	seen: Set<string>
): string {
	if (seen.has(name)) throw new Error(`Ciclo de tokens: ${[...seen, name].join(' → ')}`);
	const value = tokens.get(name);
	if (value === undefined) throw new Error(`Token inexistente: ${name}`);
	return resolveValue(tokens, value, scheme, new Set([...seen, name]));
}

/** Resolve um token até o valor final no tema pedido. */
export function resolveToken(
	tokens: Map<string, string>,
	name: string,
	scheme: ColorScheme
): string {
	return resolveName(tokens, name, scheme, new Set());
}
