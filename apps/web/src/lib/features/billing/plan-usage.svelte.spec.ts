import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { FREE, subscriptionTo, TEAM } from './plan.fixture.js';
import PlanUsage from './PlanUsage.svelte';

const show = (...args: Parameters<typeof subscriptionTo>) =>
	render(PlanUsage, { subscription: subscriptionTo(...args) });
/** O texto de cada cartão, sem os espaços da marcação. */
const cards = () =>
	page
		.getByRole('listitem')
		.elements()
		.map((card) => card.textContent.replace(/\s+/g, ' ').trim());

describe('PlanUsage', () => {
	it('abaixo de 80%, só o número', async () => {
		await show(FREE, { members: 1, customers: 39, proposals: 7 });
		expect(cards()).toEqual([
			'Pessoas 1 de 2 pessoas, contando os convites em aberto',
			'Clientes 39 de 50 clientes ativos',
			'Propostas 7 de 10 propostas neste mês. A contagem recomeça em 01/02/2027.'
		]);
	});

	it('perto, no limite e acima dizem isso em texto', async () => {
		await show(FREE, { members: 3, customers: 40, proposals: 10 });
		expect(cards()).toEqual([
			'Pessoas Acima do limite 3 de 2 pessoas, contando os convites em aberto Nada foi apagado, mas não dá para acrescentar.',
			'Clientes Perto do limite 40 de 50 clientes ativos',
			'Propostas No limite 10 de 10 propostas neste mês. A contagem recomeça em 01/02/2027.'
		]);
	});

	it('a barra não passa do fim, e some quando não há limite', async () => {
		const { container } = await show(TEAM, { members: 25, customers: 5000, proposals: 900 });
		const bars = [...container.querySelectorAll<HTMLElement>('[aria-hidden] > div')];
		expect(bars.map((bar) => bar.style.width)).toEqual(['100%', '50%']);
	});
});
