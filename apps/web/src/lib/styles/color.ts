/**
 * Conversão de cores e contraste WCAG 2.x, usados pelos testes dos tokens de design.
 * Sem dependências: só os formatos que tokens.css usa (hex e oklch).
 */

/** Cor sRGB com gama, cada canal de 0 a 1. */
export type Rgb = { r: number; g: number; b: number };

const HEX = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i;
const OKLCH = /^oklch\(\s*([\d.]+)%\s+([\d.]+)\s+([\d.]+)\s*\)$/i;

const clamp = (n: number) => Math.min(1, Math.max(0, n));

/** sRGB linear para sRGB com gama. */
const encode = (c: number) => (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);

/** sRGB com gama para linear. */
const decode = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);

function parseHex(hex: string): Rgb {
	const full =
		hex.length === 3
			? hex
					.split('')
					.map((c) => c + c)
					.join('')
			: hex;
	const channel = (i: number) => parseInt(full.slice(i, i + 2), 16) / 255;
	return { r: channel(0), g: channel(2), b: channel(4) };
}

/** OKLCH para sRGB (matrizes de Björn Ottosson), cortando o que sair da faixa. */
function parseOklch(lightnessPct: number, chroma: number, hueDeg: number): Rgb {
	const L = lightnessPct / 100;
	const h = (hueDeg * Math.PI) / 180;
	const a = chroma * Math.cos(h);
	const b = chroma * Math.sin(h);

	const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
	const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
	const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;

	return {
		r: clamp(encode(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s)),
		g: clamp(encode(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s)),
		b: clamp(encode(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s))
	};
}

/** Lê `#rgb`, `#rrggbb` ou `oklch(L% C H)`. Qualquer outro formato lança erro. */
export function parseColor(value: string): Rgb {
	const text = value.trim();
	const hex = HEX.exec(text);
	if (hex) return parseHex(hex[1]);
	const oklch = OKLCH.exec(text);
	if (oklch) return parseOklch(Number(oklch[1]), Number(oklch[2]), Number(oklch[3]));
	throw new Error(`Formato de cor não suportado: ${value}`);
}

function luminance({ r, g, b }: Rgb): number {
	return 0.2126 * decode(r) + 0.7152 * decode(g) + 0.0722 * decode(b);
}

/** Razão de contraste WCAG 2.x, de 1 a 21. */
export function contrastRatio(a: Rgb, b: Rgb): number {
	const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
	return (light + 0.05) / (dark + 0.05);
}
