import { describe, expect, it } from 'vitest';
import { tenantNav } from './nav.js';
import { ROLE_HINT } from './roles.js';

const items = (permissions: Parameters<typeof tenantNav>[0]['permissions']) =>
	tenantNav({ slug: 'atelie-lume', permissions })
		.flatMap((section) => section.items)
		.map(({ label, href }) => [label, href]);

const HOME = ['Início', '/t/atelie-lume'];
const CUSTOMERS = ['Clientes', '/t/atelie-lume/clientes'];
const CATALOG = ['Catálogo', '/t/atelie-lume/catalogo'];
const BUDGETS = ['Orçamentos', '/t/atelie-lume/orcamentos'];
const PROPOSALS = ['Propostas', '/t/atelie-lume/propostas'];
const MEMBERS = ['Membros', '/t/atelie-lume/membros'];
const SETTINGS = ['Configurações', '/t/atelie-lume/configuracoes'];

describe('tenantNav', () => {
	it('mostra só o que a função da pessoa abre', () => {
		const all = [HOME, CUSTOMERS, CATALOG, BUDGETS, PROPOSALS];
		expect(items(['tenant.update', 'members.read'])).toEqual([...all, MEMBERS, SETTINGS]);
		expect(items(['members.read'])).toEqual([...all, MEMBERS]);
		expect(items(['tenant.update'])).toEqual([...all, SETTINGS]);
		expect(items([])).toEqual(all);
	});
});

it('a dica de Vendas fala das propostas', () => {
	expect(ROLE_HINT.sales).toBe(
		'Cuida dos clientes, dos orçamentos e das propostas, e usa o catálogo, sem mudar os preços dele. Não vê a lista de membros.'
	);
});
