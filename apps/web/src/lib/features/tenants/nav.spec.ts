import { describe, expect, it } from 'vitest';
import { activeNavHref } from '#lib/components/layout/nav.js';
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
const PLAN = ['Plano', '/t/atelie-lume/configuracoes/plano'];
const SETTINGS = ['Configurações', '/t/atelie-lume/configuracoes'];

describe('tenantNav', () => {
	it('mostra só o que a função da pessoa abre', () => {
		const all = [HOME, CUSTOMERS, CATALOG, BUDGETS, PROPOSALS];
		expect(items(['tenant.update', 'members.read'])).toEqual([...all, MEMBERS, PLAN, SETTINGS]);
		expect(items(['members.read'])).toEqual([...all, MEMBERS, PLAN]);
		expect(items(['tenant.update'])).toEqual([...all, PLAN, SETTINGS]);
		expect(items([])).toEqual([...all, PLAN]);
	});

	it('na página do plano, marca Plano, e não Configurações', () => {
		const nav = tenantNav({ slug: 'atelie-lume', permissions: ['tenant.update'] });
		expect(activeNavHref(nav, PLAN[1])).toBe(PLAN[1]);
		expect(activeNavHref(nav, `${SETTINGS[1]}/auditoria`)).toBe(SETTINGS[1]);
	});
});

it('a dica de Vendas fala das propostas', () => {
	expect(ROLE_HINT.sales).toBe(
		'Cuida dos clientes, dos orçamentos e das propostas, e usa o catálogo, sem mudar os preços dele. Não vê a lista de membros.'
	);
});
