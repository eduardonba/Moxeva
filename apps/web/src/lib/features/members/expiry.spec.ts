import { describe, expect, it } from 'vitest';
import { describeExpiry } from './expiry.js';

/** 22h de 24/12 em São Paulo, quando em Londres já é dia 25. */
const NOW = Date.parse('2026-12-25T01:00:00Z');

describe('describeExpiry', () => {
	it.each([
		['7 dias depois', '2027-01-01T01:00:00Z', 'Vence em 7 dias'],
		['amanhã, daqui a 3 horas', '2026-12-25T04:00:00Z', 'Vence em 1 dia'],
		['ainda hoje', '2026-12-25T02:59:00Z', 'Vence hoje'],
		['agora', '2026-12-25T01:00:00Z', 'Vencido'],
		['ontem', '2026-12-24T01:00:00Z', 'Vencido']
	])('%s', (_, expiresAt, text) => {
		expect(describeExpiry(expiresAt, NOW)).toBe(text);
	});
});
