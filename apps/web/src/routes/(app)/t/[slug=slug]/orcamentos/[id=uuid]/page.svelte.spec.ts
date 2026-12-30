import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { budget, BUDGET_ID } from '#lib/features/budgets/budget.fixture.js';
import type { BudgetDetails } from '#lib/features/budgets/budget.js';
import { answer } from '#lib/features/proposals/proposal.fixture.js';
import type { ProposalDetails } from '#lib/features/proposals/proposal.js';
import { PROPOSAL_STATUSES, PROPOSAL_STATUS_LABEL } from '#lib/features/proposals/status.js';
import { tabDraft } from '#lib/utils/tab-draft.js';
import { answerApi, refusalOf } from '../../../../../../test/api.js';
import { tenantData } from '../../../../../../test/page-data.js';
import Page from './+page.svelte';

const show = (
	changes: Partial<BudgetDetails> = {},
	canWrite = true,
	result: object | null = null,
	approval: ProposalDetails['answer'] = null
) => render(Page, props(changes, canWrite, result, approval));
const props = (
	changes: Partial<BudgetDetails>,
	canWrite = true,
	result: object | null = null,
	approval: ProposalDetails['answer'] = null
) => ({
	data: {
		...tenantData(canWrite ? ['budgets.write' as const, 'proposals.write' as const] : []),
		budget: budget(changes),
		history: { items: [], page: 1, page_size: 25, total: 0 },
		approval
	},
	params: { slug: 'atelie-lume', id: BUDGET_ID },
	form: result as never
});
const approved = {
	state: 'approved',
	locked: true,
	customer_locked: true,
	proposals: [
		{
			id: '01a29fd5-236a-75ed-9575-d0b687496ed6',
			version: 1,
			state: 'approved',
			total: '45.00',
			sent_at: '2026-12-24T12:00:00Z',
			closed_at: '2026-12-25T17:30:00Z'
		}
	]
} satisfies Partial<BudgetDetails>;
const button = (name: string) => page.getByRole('button', { name, exact: true });

beforeEach(() => sessionStorage.clear());
afterEach(() => vi.restoreAllMocks());

describe('/t/[slug]/orcamentos/[id]', () => {
	it('quem pode mudar edita ali mesmo', async () => {
		await show();
		expect(document.title).toBe('Ateliê Lume: orçamento 12 — Moxeva');
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Orçamento 12');
		await expect
			.element(page.getByRole('textbox', { name: 'Título', exact: true }))
			.toHaveValue('Reforma da loja');
		for (const name of ['Duplicar', 'Arquivar', 'Excluir']) {
			await expect.element(button(name)).toBeEnabled();
		}
	});

	it('com mudanças por salvar, duplicar espera e diz por quê', async () => {
		await show();
		await page.getByRole('textbox', { name: 'Título', exact: true }).fill('Outro');
		await expect.element(button('Duplicar')).toBeDisabled();
		await expect
			.element(button('Duplicar'))
			.toHaveAccessibleDescription('Salve antes de duplicar.');
	});

	it('excluir diz que o número não volta', async () => {
		await show();
		await button('Excluir').click();
		await expect
			.element(page.getByRole('dialog', { name: 'Excluir o orçamento 12?' }))
			.toMatchTextContent(/número 12 não será usado de novo/);
	});

	it('excluir sem ter confirmado: a página pergunta', async () => {
		await show({}, true, { place: 'orcamento', confirming: true });
		await expect.element(page.getByRole('alert')).toMatchTextContent(/Excluir o orçamento 12\?/);
	});

	it.each(PROPOSAL_STATUSES)('mostra a situação ao lado do título: %s', async (state) => {
		await show({ state }, false);
		await expect.element(page.getByText(PROPOSAL_STATUS_LABEL[state])).toBeVisible();
	});

	it('sem proposta, diz isso', async () => {
		await show({}, false);
		await expect.element(page.getByText('Sem proposta', { exact: true })).toBeVisible();
	});

	it('com mudanças por salvar, criar a proposta espera', async () => {
		await show();
		await expect.element(button('Criar proposta')).toBeEnabled();
		await page.getByRole('textbox', { name: 'Título', exact: true }).fill('Outro');
		await expect.element(button('Criar proposta')).toBeDisabled();
	});

	it.each([
		['draft', 'Exclua o rascunho da proposta antes.'],
		['canceled', 'Este orçamento tem proposta, então só pode ser arquivado.']
	] as const)('com proposta %s, excluir vira explicação', async (state, text) => {
		await show({ proposals: [{ ...approved.proposals[0], state }] });
		await expect.element(page.getByText(text)).toBeVisible();
		expect(button('Excluir').query()).toBeNull();
	});

	it.each([
		[answer(), 'Este é o conteúdo que o cliente aprovou em 25/12/2026.'],
		[
			answer({ by_client: false, name: 'Ana Lima' }),
			'Este é o conteúdo que Ana Lima registrou como aprovado em 25/12/2026.'
		]
	])('aprovado, só dá para ler: diz quem aprovou', async (approval, text) => {
		const { container } = await show(approved, true, null, approval);
		await expect
			.element(page.getByText(`${text} Para mudar algo, duplique o orçamento.`))
			.toBeVisible();
		expect(container.querySelector('input:not([type=hidden]), textarea')).toBeNull();
		await expect.element(button('Duplicar')).toBeEnabled();
	});

	it('aprovado com o editor aberto: o digitado fica até a pessoa pedir para ver', async () => {
		answerApi(() => refusalOf(409, 'already-approved'));
		const { rerender } = await show();
		const title = page.getByRole('textbox', { name: 'Título', exact: true });
		await title.fill('Meu');
		await button('Salvar').click();
		await expect
			.element(page.getByRole('alert'))
			.toMatchTextContent(/Uma proposta deste orçamento já foi aprovada\./);
		await rerender(props(approved, true, null, answer()));
		await expect.element(title).toHaveValue('Meu');
		await button('Ver o conteúdo aprovado').click();
		await expect.element(page.getByText(/o cliente aprovou em/)).toBeVisible();
		expect(title.query()).toBeNull();
	});

	it('aberto de novo depois de aprovado: avisa do que ficou por salvar na aba', async () => {
		const copy = tabDraft(`orcamento:${BUDGET_ID}`, tenantData([]).me.email);
		copy.write({ revision: 3 });
		await show(approved, true, null, answer());
		const notice = page.getByText(
			'Esta aba ainda guarda mudanças que você não salvou. O orçamento foi aprovado, e elas não podem mais entrar nele.'
		);
		await expect.element(notice).toBeVisible();
		await expect.element(page.getByText(/o cliente aprovou em/)).toBeVisible();
		await button('Descartar').click();
		await expect.element(notice).not.toBeInTheDocument();
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveFocus();
		expect(copy.read()).toBeUndefined();
	});

	it('aprovado sem nada por salvar: nenhum aviso', async () => {
		await show(approved, true, null, answer());
		await expect.element(page.getByText(/o cliente aprovou em/)).toBeVisible();
		expect(button('Descartar').query()).toBeNull();
	});

	describe('PDF', () => {
		const pdf = () => page.getByRole('link', { name: 'Baixar PDF', exact: true });
		const saved = page.getByText('O PDF traz a última versão salva.');

		it.each([true, false])('do orçamento com itens, para qualquer função: %s', async (canWrite) => {
			await show({}, canWrite);
			await expect
				.element(pdf())
				.toHaveAttribute('href', `/t/atelie-lume/orcamentos/${BUDGET_ID}/pdf`);
			await expect.element(pdf()).not.toHaveAttribute('download');
			expect(saved.query()).toBeNull();
		});

		it('sem itens, não', async () => {
			await show({ items: [], subtotal: '0.00', total: '0.00' });
			await expect.element(button('Duplicar')).toBeVisible();
			expect(pdf().query()).toBeNull();
		});

		it('com mudanças por salvar, avisa o que vem nele e não tira a pessoa da página', async () => {
			await show();
			await page.getByRole('textbox', { name: 'Título', exact: true }).fill('Outro');
			await expect.element(saved).toBeVisible();
			await expect.element(pdf()).toHaveAccessibleDescription('O PDF traz a última versão salva.');
			// Na mesma aba, o navegador perguntaria se a pessoa quer sair sem salvar.
			await expect.element(pdf()).toHaveAttribute('target', '_blank');
		});
	});

	it('quem só lê vê tudo, sem nenhuma ação', async () => {
		const { container } = await show({ archived: true }, false);
		await expect.element(page.getByText('Reforma da loja')).toBeVisible();
		await expect.element(page.getByText('Arquivado', { exact: true })).toBeVisible();
		expect(container.querySelector('form, button, input, noscript')).toBeNull();
	});
});
