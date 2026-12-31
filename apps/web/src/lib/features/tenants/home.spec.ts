import { describe, expect, it } from 'vitest';
import { homePath } from './home.js';

const tenant = (slug: string) => ({ slug, name: slug, role: 'owner' as const, suspended: false });
const lume = tenant('atelie-lume');
const beta = tenant('beta');

describe('homePath', () => {
	it.each([
		['a última empresa aberta', [lume, beta], 'beta', '/t/beta'],
		['a única que tem, sem nenhuma aberta', [lume], null, '/t/atelie-lume'],
		['a lista, com duas ou mais e nenhuma aberta', [lume, beta], null, '/empresas'],
		['criar a primeira', [], null, '/empresas/nova'],
		['a lista, se saiu da última', [lume, beta], 'gama', '/empresas'],
		['a única que sobrou, se saiu da última', [lume], 'gama', '/t/atelie-lume']
	])('leva para %s', (_, tenants, last_tenant, path) => {
		expect(homePath({ tenants, last_tenant })).toBe(path);
	});
});
