import { isHttpError } from '@sveltejs/kit';
import { describe, expect, it } from 'vitest';
import { FORBIDDEN_MESSAGE, SUSPENDED_MESSAGE } from '#lib/config/messages.js';
import { requirePermission } from './require.js';

const suspension = { since: '2027-01-12T15:00:00Z', reason: null };

function refusal(tenant: Parameters<typeof requirePermission>[0]) {
	try {
		requirePermission(tenant, 'customers.write');
	} catch (cause) {
		return isHttpError(cause) ? [cause.status, cause.body.message] : cause;
	}
}

describe('requirePermission', () => {
	it('deixa passar quem pode, e diz por que barrou quem não pode', () => {
		expect(refusal({ permissions: ['customers.write'], suspension: null })).toBeUndefined();
		expect(refusal({ permissions: [], suspension: null })).toEqual([403, FORBIDDEN_MESSAGE]);
		expect(refusal({ permissions: [], suspension })).toEqual([403, SUSPENDED_MESSAGE]);
	});
});
