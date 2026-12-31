import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { FREE, PLANS, PROFESSIONAL, subscriptionTo, TEAM } from './plan.fixture.js';
import PlanTable from './PlanTable.svelte';

const show = (subscription = subscriptionTo(PROFESSIONAL), canChange = true) =>
	render(PlanTable, { plans: PLANS, subscription, canChange });
const row = (name: string) => page.getByRole('row').filter({ hasText: name });
const buttons = () =>
	page
		.getByRole('button')
		.elements()
		.map((button) => button.textContent.trim());

describe('PlanTable', () => {
	it('compara os planos, com o atual e o que não tem limite em texto', async () => {
		await page.viewport(1280, 800);
		await show();
		await expect.element(row('Profissional').getByText('Plano atual')).toBeVisible();
		await expect.element(page.getByText('Plano atual')).toBeVisible();
		for (const name of [/^R\$\s39,00$/, '5', '1.000', '100']) {
			await expect
				.element(row('Profissional').getByRole('cell', { name, exact: true }))
				.toBeVisible();
		}
		await expect.element(row('Equipe').getByRole('cell', { name: 'Sem limite' })).toBeVisible();
	});

	it('cada botão troca para outro plano e traz o aviso', async () => {
		await page.viewport(1280, 800);
		await show();
		expect(buttons()).toEqual(['Mudar para o Grátis', 'Mudar para o Equipe']);
		for (const name of ['Grátis', 'Equipe']) {
			await expect
				.element(row(name).getByRole('cell', { name: /Nada será cobrado\.$/ }))
				.toBeVisible();
		}
	});

	it('quem não troca não vê botões', async () => {
		await page.viewport(1280, 800);
		await show(undefined, false);
		expect(buttons()).toEqual([]);
		expect(page.getByRole('columnheader').elements()).toHaveLength(5);
	});

	it('com uma troca marcada, o plano que vem diz desde quando, sem botão', async () => {
		await page.viewport(1280, 800);
		await show(subscriptionTo(TEAM, {}, FREE));
		await expect.element(row('Grátis').getByText('A partir de 01/02/2027')).toBeVisible();
		expect(buttons()).toEqual(['Mudar para o Profissional']);
	});

	it('descer pergunta antes, com os números da empresa', async () => {
		await page.viewport(1280, 800);
		await show(subscriptionTo(PROFESSIONAL, { members: 3 }));
		await page.getByRole('button', { name: 'Mudar para o Grátis' }).click();
		const dialog = page.getByRole('dialog', { name: 'Mudar para o Grátis?' });
		await expect.element(dialog.getByText(/Ela tem 3 pessoas/)).toBeVisible();
		await expect.element(dialog.getByRole('button', { name: 'Mudar em 01/02/2027' })).toBeVisible();
	});

	it('a 375 px vira uma lista, sem rolar para o lado', async () => {
		await page.viewport(375, 800);
		const { container } = await show();
		expect(page.getByRole('columnheader').elements()).toHaveLength(1);
		await expect
			.element(
				row('Profissional').getByText('5 pessoas · 1.000 clientes ativos · 100 propostas por mês')
			)
			.toBeVisible();
		await expect.element(row('Equipe').getByText(/propostas sem limite$/)).toBeVisible();
		expect(buttons()).toEqual(['Mudar para o Grátis', 'Mudar para o Equipe']);
		const area = container.querySelector('table')!.parentElement!;
		expect(area.scrollWidth).toBe(area.clientWidth);
	});
});
