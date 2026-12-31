import { readdirSync, readFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { FREE, PROFESSIONAL, subscriptionTo, TEAM } from './plan.fixture.js';
import { describeChange, levelOf, limitNotice, lowerQuestion, usageLines } from './plan.js';

describe('levelOf', () => {
	it.each([
		[0, 100, 'ok'],
		[79, 100, 'ok'],
		[80, 100, 'near'],
		[99, 100, 'near'],
		[100, 100, 'full'],
		[101, 100, 'over'],
		[1, 2, 'ok'],
		[4, 5, 'near'],
		[5000, null, 'ok']
	] as const)('%i de %s: %s', (used, max, level) => {
		expect(levelOf(used, max)).toBe(level);
	});
});

describe('usageLines', () => {
	const texts = (...args: Parameters<typeof subscriptionTo>) =>
		usageLines(subscriptionTo(...args)).map(({ text }) => text);

	it('diz o que entra em cada conta e quando a das propostas recomeça', () => {
		expect(texts(FREE, { members: 2, customers: 31, proposals: 4 })).toEqual([
			'2 de 2 pessoas, contando os convites em aberto',
			'31 de 50 clientes ativos',
			'4 de 10 propostas neste mês. A contagem recomeça em 01/02/2027.'
		]);
	});

	it('sem limite, não há o que recomeçar', () => {
		expect(texts(TEAM, { customers: 1200, proposals: 1 })).toEqual([
			'1 de 20 pessoas, contando os convites em aberto',
			'1.200 de 10.000 clientes ativos',
			'1 proposta neste mês. Sem limite.'
		]);
	});
});

describe('lowerQuestion', () => {
	it('quando tudo cabe, diz até onde o plano vai', () => {
		const question = lowerQuestion(subscriptionTo(TEAM, { proposals: 300 }), FREE);
		expect(question).toMatchObject({
			title: 'Mudar para o Grátis?',
			confirmLabel: 'Mudar em 01/02/2027',
			description:
				'Em 01/02/2027, a empresa passa ao Grátis. Ele vai até 2 pessoas e 50 clientes ativos, com 10 propostas por mês. Nada é apagado. Até lá, dá para desistir.'
		});
	});

	it('quando algo passa, diz quanto a empresa tem e o que deixa de dar', () => {
		const question = lowerQuestion(subscriptionTo(TEAM, { members: 3, customers: 1200 }), FREE);
		expect(question.description).toBe(
			'Em 01/02/2027, a empresa passa ao Grátis. Ela tem 3 pessoas, contando os convites em aberto, e o Grátis vai até 2: ninguém sai e nada é apagado, mas não dará para convidar, e quem ainda não aceitou o convite pode ficar sem vaga. Ela tem 1.200 clientes ativos, e o Grátis vai até 50: nenhum é apagado, mas não dará para cadastrar. Até lá, dá para desistir.'
		);
		const exact = lowerQuestion(
			subscriptionTo(TEAM, { members: 5, customers: 1200 }),
			PROFESSIONAL
		);
		expect(exact.description).not.toContain('Ela tem 5 pessoas');
		expect(exact.description).toContain('o Profissional vai até 1.000');
	});
});

describe('limitNotice', () => {
	const at = (used: number, resource: 'members' | 'customers' | 'proposals', plan = PROFESSIONAL) =>
		limitNotice(subscriptionTo(plan, { [resource]: used }), resource);

	it('nada abaixo de 80%, nem quando não há limite', () => {
		expect(at(3, 'members')).toBeUndefined();
		expect(at(799, 'customers')).toBeUndefined();
		expect(at(5000, 'proposals', TEAM)).toBeUndefined();
	});

	it.each([
		[4, 'members', 'Resta 1 vaga para convidar no plano Profissional.'],
		[800, 'customers', 'Restam 200 clientes no plano Profissional.'],
		[999, 'customers', 'Resta 1 cliente no plano Profissional.'],
		[99, 'proposals', 'Resta 1 proposta neste mês no plano Profissional.'],
		[80, 'proposals', 'Restam 20 propostas neste mês no plano Profissional.'],
		[
			5,
			'members',
			'A empresa está no limite de 5 pessoas, contando os convites em aberto, do plano Profissional.'
		],
		[1000, 'customers', 'A empresa está no limite de 1.000 clientes ativos do plano Profissional.'],
		[101, 'proposals', 'A empresa passou do limite de 100 propostas por mês do plano Profissional.']
	] as const)('%i de %s', (used, resource, text) => {
		expect(at(used, resource)).toBe(text);
	});
});

describe('describeChange', () => {
	it('segue a resposta, e não o que se pediu', () => {
		expect(describeChange(subscriptionTo(TEAM), 'team')).toBe('A empresa está no plano Equipe.');
		expect(describeChange(subscriptionTo(TEAM, {}, PROFESSIONAL), 'professional')).toBe(
			'Troca marcada: a empresa passa ao Profissional em 01/02/2027.'
		);
	});
});

/** Os componentes e as páginas do site, sem os que só existem para testes. */
function svelteFiles(): { name: string; route: boolean; code: string }[] {
	const root = fileURLToPath(new URL('../../../', import.meta.url));
	return readdirSync(root, { recursive: true, encoding: 'utf8' })
		.filter((path) => path.endsWith('.svelte') && !path.endsWith('.test.svelte'))
		.map((path) => ({
			name: basename(path),
			route: path.startsWith('routes'),
			code: readFileSync(join(root, path), 'utf8')
		}));
}

it('todo preço tem o aviso', () => {
	const files = svelteFiles();
	const priced = files.filter(({ code }) => code.includes('price_monthly'));
	expect(priced.map(({ name }) => name)).toEqual(['PlanTable.svelte']);
	// Quem mostra o preço, e toda página que usa quem mostra: em algum caso o botão não aparece.
	const pages = files.filter(
		({ route, code }) => route && priced.some(({ name }) => code.includes(`/${name}'`))
	);
	expect(pages.length).toBeGreaterThan(0);
	for (const { name, code } of [...priced, ...pages]) expect(code, name).toContain('<DemoNotice');
});
