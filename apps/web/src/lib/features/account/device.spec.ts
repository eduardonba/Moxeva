import { describe, expect, it } from 'vitest';
import { describeDevice, describeLastSeen } from './device.js';

const WINDOWS = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)';
const MAC = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)';
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 19_0 like Mac OS X)';
const ANDROID = 'Mozilla/5.0 (Linux; Android 16; Pixel 9)';
const WEBKIT = 'AppleWebKit/537.36 (KHTML, like Gecko)';

describe('describeDevice', () => {
	it.each([
		[`${WINDOWS} ${WEBKIT} Chrome/147.0.0.0 Safari/537.36`, 'Chrome no Windows'],
		[`${WINDOWS} ${WEBKIT} Chrome/147.0.0.0 Safari/537.36 Edg/147.0`, 'Edge no Windows'],
		['Mozilla/5.0 (X11; Linux x86_64; rv:148.0) Gecko/20100101 Firefox/148.0', 'Firefox no Linux'],
		[`${MAC} AppleWebKit/605.1.15 Version/19.0 Safari/605.1.15`, 'Safari no Mac'],
		[`${IPHONE} AppleWebKit/605.1.15 Version/19.0 Mobile/15E148 Safari/604.1`, 'Safari no iPhone'],
		[`${IPHONE} AppleWebKit/605.1.15 CriOS/147.0 Mobile/15E148 Safari/604.1`, 'Chrome no iPhone'],
		[`${ANDROID} ${WEBKIT} Chrome/147.0.0.0 Mobile Safari/537.36`, 'Chrome no Android'],
		[`${WINDOWS} Algo/1.0`, 'Navegador no Windows'],
		['curl/8.0', 'Navegador desconhecido'],
		['<script>alert(1)</script>', 'Navegador desconhecido'],
		['', 'Navegador desconhecido'],
		[null, 'Navegador desconhecido']
	])('%s', (userAgent, expected) => {
		expect(describeDevice(userAgent)).toBe(expected);
	});
});

describe('describeLastSeen', () => {
	const now = Date.parse('2026-12-22T12:00:00Z');
	it.each([
		['2026-12-22T11:55:00Z', 'Em uso agora'],
		['2026-12-22T12:01:00Z', 'Em uso agora'],
		['2026-12-22T11:30:00Z', 'Último uso há 30 minutos'],
		['2026-12-22T09:10:00Z', 'Último uso há 2 horas'],
		['2026-12-21T11:00:00Z', 'Último uso ontem'],
		['2026-12-17T12:00:00Z', 'Último uso há 5 dias']
	])('%s', (lastSeenAt, expected) => {
		expect(describeLastSeen(lastSeenAt, now)).toBe(expected);
	});
});
