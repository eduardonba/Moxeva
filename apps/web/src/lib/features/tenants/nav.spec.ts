import { describe, expect, it } from 'vitest';
import { tenantNav } from './nav.js';

const items = (permissions: Parameters<typeof tenantNav>[0]['permissions']) =>
	tenantNav({ slug: 'atelie-lume', permissions })
		.flatMap((section) => section.items)
		.map(({ label, href }) => [label, href]);

const HOME = ['Início', '/t/atelie-lume'];
const MEMBERS = ['Membros', '/t/atelie-lume/membros'];
const SETTINGS = ['Configurações', '/t/atelie-lume/configuracoes'];

describe('tenantNav', () => {
	it('mostra só o que a função da pessoa abre', () => {
		expect(items(['tenant.update', 'members.read'])).toEqual([HOME, MEMBERS, SETTINGS]);
		expect(items(['members.read'])).toEqual([HOME, MEMBERS]);
		expect(items(['tenant.update'])).toEqual([HOME, SETTINGS]);
		expect(items([])).toEqual([HOME]);
	});
});
