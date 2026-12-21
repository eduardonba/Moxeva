import { describe, expect, it } from 'vitest';
import { contrastRatio, parseColor, type Rgb } from './color.js';

const ratio = (a: string, b: string) => contrastRatio(parseColor(a), parseColor(b));
const maxChannelDiff = (a: Rgb, b: Rgb) =>
	Math.max(Math.abs(a.r - b.r), Math.abs(a.g - b.g), Math.abs(a.b - b.b));

describe('contrastRatio', () => {
	it('branco sobre o azul do botão (#2F6BC4) dá 5,22', () => {
		expect(ratio('#FFFFFF', '#2F6BC4')).toBeCloseTo(5.22, 2);
	});
	it('#60A5FA sobre branco dá 2,54', () => {
		expect(ratio('#60A5FA', '#FFFFFF')).toBeCloseTo(2.54, 2);
	});
	it('stone-900 sobre branco dá 17,49', () => {
		expect(ratio('#1C1917', '#FFFFFF')).toBeCloseTo(17.49, 2);
	});
});

describe('parseColor', () => {
	it('converte oklch do accent-400 para #60A5FA', () => {
		expect(
			maxChannelDiff(parseColor('oklch(71.4% 0.143 254.6)'), parseColor('#60A5FA'))
		).toBeLessThanOrEqual(1 / 255);
	});
	it('converte oklch do accent-600 para #2F6BC4', () => {
		expect(
			maxChannelDiff(parseColor('oklch(53.6% 0.152 258.4)'), parseColor('#2F6BC4'))
		).toBeLessThanOrEqual(1 / 255);
	});
	it('aceita hex curto', () => {
		expect(parseColor('#fff')).toEqual({ r: 1, g: 1, b: 1 });
	});
	it.each(['red', 'rgb(0 0 0)', '#12345', 'oklch(50% 0.1)'])('recusa %s', (value) => {
		expect(() => parseColor(value)).toThrow();
	});
});
