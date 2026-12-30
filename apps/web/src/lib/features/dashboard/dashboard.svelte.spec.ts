import { afterEach, describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { formatCurrency } from '#lib/utils/format.js';
import { activity, dashboard, DAYS } from './dashboard.fixture.js';
import Indicators from './Indicators.svelte';
import NextSteps from './NextSteps.svelte';
import PeriodLinks from './PeriodLinks.svelte';
import RecentActivity from './RecentActivity.svelte';
import SentApprovedChart from './SentApprovedChart.svelte';

/** O Intl põe um espaço que não quebra depois de "R$". */
const plain = (text: string | null | undefined) =>
	(text ?? '').replaceAll('\u00a0', ' ').replace(/\s+/g, ' ').trim();

afterEach(() => page.viewport(1280, 800));

describe('Indicators', () => {
	const cards = (container: Element) =>
		[...container.querySelectorAll('dl > div')].map((card) =>
			[...card.children].map((line) => plain(line.textContent))
		);

	it('cada cartão tem o número, o valor e o que ele conta', async () => {
		const { container } = await render(Indicators, { dashboard: dashboard() });
		expect(cards(container)).toEqual([
			['Clientes', '1.234', 'Clientes ativos hoje'],
			['Orçamentos', '8', 'R$ 15.000,00', 'Criados no período'],
			['Propostas em aberto', '3', 'R$ 4.200,50', 'Enviadas e no prazo, hoje'],
			['Propostas aprovadas', '2', 'R$ 3.100,00', 'Aprovadas no período'],
			['Taxa de conversão', '67%', 'Aprovados entre os encerrados: 2 de 3']
		]);
	});

	it('taxa vazia é um traço', async () => {
		const { container } = await render(Indicators, {
			dashboard: dashboard({
				closed: 0,
				conversion: null,
				approved: { count: 0, total: '0.00' }
			})
		});
		expect(cards(container).at(-1)).toEqual([
			'Taxa de conversão',
			'—',
			'Nenhuma proposta encerrada no período'
		]);
	});

	it('um valor enorme cabe no cartão a 375 px', async () => {
		await page.viewport(375, 800);
		const { container } = await render(Indicators, {
			dashboard: dashboard({ open: { count: 20_000, total: '999999999999.99' } })
		});
		for (const card of container.querySelectorAll('dl > div')) {
			expect(card.scrollWidth).toBeLessThanOrEqual(card.clientWidth);
		}
	});
});

describe('SentApprovedChart', () => {
	const ticks = (container: Element) => [
		...container.querySelectorAll('.lc-axis.placement-bottom text')
	];

	it('tabela e gráfico têm os mesmos números', async () => {
		const { container } = await render(SentApprovedChart, { points: DAYS, period: '30d' });
		await page.getByText('Ver os números').click();
		const rows = [...container.querySelectorAll('tbody tr')].map((row) =>
			[...row.children].map((cell) => plain(cell.textContent))
		);
		expect(rows).toHaveLength(30);
		expect(rows).toEqual(
			DAYS.map(({ day, sent, approved }) => [
				`${day.slice(8)}/${day.slice(5, 7)}`,
				plain(formatCurrency(sent)),
				plain(formatCurrency(approved))
			])
		);
		await expect.element(page.getByRole('table')).toHaveAccessibleName(/por dia/);
	});

	it.each([
		['30d', DAYS],
		[
			'12m',
			Array.from({ length: 12 }, (_, month) => ({
				day: `2026-${String(month + 1).padStart(2, '0')}-01`,
				sent: '99999999.00',
				approved: '1.00'
			}))
		]
	] as const)('eixo legível a 375 px: %s', async (period, points) => {
		await page.viewport(375, 800);
		const { container } = await render(SentApprovedChart, { points: [...points], period });
		await expect.poll(() => ticks(container).length, { timeout: 20_000 }).toBeGreaterThan(2);
		const boxes = ticks(container).map((tick) => tick.getBoundingClientRect());
		boxes.slice(1).forEach((box, index) => expect(box.left).toBeGreaterThan(boxes[index].right));
		const figure = container.querySelector('figure')!.getBoundingClientRect();
		for (const label of container.querySelectorAll('figure text')) {
			const { left, right } = label.getBoundingClientRect();
			expect(left).toBeGreaterThanOrEqual(figure.left);
			expect(right).toBeLessThanOrEqual(figure.right + 8);
		}
	});

	it('só carrega o gráfico quando ele chega perto da tela', async () => {
		await page.viewport(375, 600);
		const { container } = await render(SentApprovedChart, { points: DAYS, period: '30d' });
		const host = container.closest('body')!;
		const spacer = document.createElement('div');
		spacer.style.height = '3000px';
		// Um segundo gráfico, bem abaixo da dobra.
		host.append(spacer);
		const below = await render(SentApprovedChart, { points: DAYS, period: '30d' });
		host.append(below.container);
		await expect.poll(() => container.querySelector('svg'), { timeout: 20_000 }).not.toBeNull();
		expect(below.container.querySelector('svg.lc-svg, figure svg')).toBeNull();
		below.container.scrollIntoView();
		await expect
			.poll(() => below.container.querySelector('figure svg'), { timeout: 20_000 })
			.not.toBeNull();
		spacer.remove();
	});

	it('sem nenhum valor no período, diz isso em vez de desenhar uma linha no zero', async () => {
		const points = DAYS.map(({ day }) => ({ day, sent: '0.00', approved: '0.00' }));
		const { container } = await render(SentApprovedChart, { points, period: '90d' });
		await expect
			.element(page.getByText('Nenhuma proposta enviada ou aprovada no período.'))
			.toBeVisible();
		expect(container.querySelector('figure, table')).toBeNull();
	});
});

describe('RecentActivity', () => {
	const href = (item: { proposal_id: string | null; budget_id: string }) =>
		item.proposal_id ? `/propostas/${item.proposal_id}` : `/orcamentos/${item.budget_id}`;

	it('cada uma leva à proposta ou, sem ela, ao orçamento', async () => {
		const created = activity({ kind: 'created', proposal_id: null });
		await render(RecentActivity, { activities: [activity(), created], href });
		await expect
			.element(page.getByRole('link', { name: 'Ateliê Lume aprovou a proposta 12' }))
			.toHaveAttribute('href', `/propostas/${activity().proposal_id}`);
		await expect
			.element(page.getByRole('link', { name: 'Orçamento 12 criado para Ateliê Lume' }))
			.toHaveAttribute('href', `/orcamentos/${created.budget_id}`);
		await expect.element(page.getByText('26/12/2026, 12:30').first()).toBeVisible();
	});

	it('sem nenhuma, a seção não aparece', async () => {
		const { container } = await render(RecentActivity, { activities: [], href });
		expect(container.querySelector('section')).toBeNull();
	});
});

describe('PeriodLinks', () => {
	it('são links, e só o atual está marcado', async () => {
		await render(PeriodLinks, { address: '/t/lume', period: '90d' });
		const links = page.getByRole('navigation', { name: 'Período' }).getByRole('link');
		expect(
			links
				.elements()
				.map((link) => [
					plain(link.textContent),
					link.getAttribute('href'),
					link.getAttribute('aria-current')
				])
		).toEqual([
			['30 dias', '/t/lume', null],
			['90 dias', '/t/lume?periodo=90d', 'true'],
			['12 meses', '/t/lume?periodo=12m', null]
		]);
	});
});

describe('NextSteps', () => {
	const links = { newCustomer: '/clientes/novo', newBudget: '/orcamentos/novo' };
	const steps = () =>
		page
			.getByRole('listitem')
			.elements()
			.map((step) => plain(step.textContent));

	it('começa pelo cliente', async () => {
		await render(NextSteps, { hasCustomer: false, canCustomer: true, canBudget: true, ...links });
		await expect
			.element(page.getByRole('link', { name: 'Cadastrar cliente' }))
			.toHaveAttribute('href', '/clientes/novo');
		await expect
			.element(page.getByRole('link', { name: 'Novo orçamento' }))
			.toHaveAttribute('href', '/orcamentos/novo');
		expect(steps()[0]).not.toContain('Feito');
	});

	it('com um cliente, o primeiro passo está feito', async () => {
		await render(NextSteps, { hasCustomer: true, canCustomer: true, canBudget: true, ...links });
		expect(steps()[0]).toContain('Feito');
		expect(steps()[1]).not.toContain('Feito');
		expect(page.getByRole('link', { name: 'Cadastrar cliente' }).query()).toBeNull();
	});

	it('leitura não vê botões que não pode usar', async () => {
		await render(NextSteps, { hasCustomer: false, canCustomer: false, canBudget: false, ...links });
		await expect.element(page.getByText('Cadastre um cliente')).toBeVisible();
		await expect.element(page.getByText('Monte o primeiro orçamento')).toBeVisible();
		expect(page.getByRole('link').elements()).toHaveLength(0);
	});
});
