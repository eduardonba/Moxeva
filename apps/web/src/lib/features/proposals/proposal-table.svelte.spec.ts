import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { PROPOSAL_ID, proposalSummary } from './proposal.fixture.js';
import ProposalTable from './ProposalTable.svelte';

const href = (id: string) => `/t/lume/propostas/${id}`;
const visible = (container: Element) =>
	[...container.querySelectorAll<HTMLElement>('tbody tr:first-child td')]
		.filter((cell) => cell.offsetParent !== null)
		.map((cell) => cell.innerText.trim().replace(/\s+/g, ' '));

describe('ProposalTable', () => {
	it('número, versão, título, cliente, situação, validade e total', async () => {
		await page.viewport(1280, 800);
		const { container } = await render(ProposalTable, {
			proposals: [proposalSummary({ version: 2 })],
			href
		});
		expect(visible(container)).toEqual([
			'12',
			'2',
			'Reforma da loja',
			'Ótica Central',
			'Enviada',
			'31/01/2027',
			'R$ 45,00'
		]);
		await expect
			.element(page.getByRole('link', { name: 'Reforma da loja' }))
			.toHaveAttribute('href', href(PROPOSAL_ID));
	});

	it('o rascunho que sobra depois de outra versão aprovada não mostra total', async () => {
		await page.viewport(1280, 800);
		const { container } = await render(ProposalTable, {
			proposals: [proposalSummary({ state: 'draft', total: null })],
			href
		});
		expect(visible(container).at(-1)).toBe('—');
	});

	it('no celular ficam o título, a situação e o total', async () => {
		await page.viewport(375, 800);
		const { container } = await render(ProposalTable, {
			proposals: [proposalSummary({ title: 'W'.repeat(120), total: '9999999999.99' })],
			href
		});
		const [title, total, ...others] = visible(container);
		expect(title).toMatch(/^W+ .*Enviada/);
		expect(total).toBe('R$ 9.999.999.999,99');
		expect(others).toEqual([]);
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});

	it('um rascunho pode não ter validade', async () => {
		await page.viewport(1280, 800);
		const { container } = await render(ProposalTable, {
			proposals: [proposalSummary({ state: 'draft', valid_until: null, sent_at: null })],
			href
		});
		expect(visible(container)[5]).toBe('—');
	});
});
