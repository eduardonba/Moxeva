import { describe, expect, it } from 'vitest';
import { tenantNav } from './nav.js';

const items = (permissions: Parameters<typeof tenantNav>[0]['permissions']) =>
	tenantNav({ slug: 'atelie-lume', permissions })
		.flatMap((section) => section.items)
		.map(({ label, href }) => [label, href]);

const HOME = ['Início', '/t/atelie-lume'];

describe('tenantNav', () => {
	it('quem pode alterar a empresa vê as configurações', () => {
		expect(items(['tenant.update', 'members.read'])).toEqual([
			HOME,
			['Configurações', '/t/atelie-lume/configuracoes']
		]);
	});

	it('quem só pode ver a empresa não vê', () => {
		expect(items(['members.read'])).toEqual([HOME]);
	});
});
