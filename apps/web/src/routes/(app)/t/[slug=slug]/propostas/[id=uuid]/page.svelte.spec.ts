import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import {
	answer,
	BUDGET_ID,
	proposal,
	PROPOSAL_ID
} from '#lib/features/proposals/proposal.fixture.js';
import { toProposalForm, type ProposalDetails } from '#lib/features/proposals/proposal.js';
import { proposalSchema, type ProposalData } from '#lib/schemas/proposal.js';
import { CONFIRMED } from '#lib/utils/action.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { tenantData } from '../../../../../../test/page-data.js';
import Page from './+page.svelte';

const URL_ = 'https://app.exemplo/p/segredo';
const OTHER_ID = '01a29fd5-236a-75ed-9575-d0b687496ed7';

interface Extra {
	canWrite?: boolean;
	link?: { url?: string; message?: string };
	next?: { draft: string | null };
	result?: object | null;
}
async function props(
	changes: Partial<ProposalDetails>,
	{ canWrite = true, link, next, result = null }: Extra = {}
) {
	const saved = proposal(changes);
	return {
		data: {
			...tenantData(canWrite ? ['proposals.write' as const] : []),
			proposal: saved,
			form:
				canWrite && saved.state === 'draft'
					? await superValidate<ProposalData, FormMessage>(
							toProposalForm(saved),
							zod4(proposalSchema),
							{ errors: false }
						)
					: undefined,
			link,
			next,
			planNotice: undefined
		},
		params: { slug: 'atelie-lume', id: PROPOSAL_ID },
		form: result as never
	};
}
const show = async (changes: Partial<ProposalDetails> = {}, extra?: Extra) =>
	render(Page, await props(changes, extra));
const button = (name: string) => page.getByRole('button', { name, exact: true });
const field = (name: string) => page.getByRole('textbox', { name, exact: true });
const dialog = (name: string) => page.getByRole('dialog', { name });

/** O que vai para o servidor ao confirmar na janela. */
async function confirmed(open: string, confirm: string) {
	const send = vi.spyOn(window, 'fetch').mockReturnValue(new Promise(() => undefined));
	await button(open).click();
	await page.getByRole('dialog').getByRole('button', { name: confirm }).dblClick();
	await vi.waitFor(() => expect(send).toHaveBeenCalled());
	expect(send).toHaveBeenCalledTimes(1);
	const [url, init] = send.mock.calls[0];
	const body = new URLSearchParams(init!.body as URLSearchParams);
	return [new URL(url as URL).search, Object.fromEntries(body)];
}

afterEach(() => vi.restoreAllMocks());

describe('rascunho', () => {
	it('o formulário em cima e a folha embaixo, como o cliente vai ver', async () => {
		await show({ terms: 'Sinal de 50%' });
		expect(document.title).toBe('Ateliê Lume: proposta 12 — Moxeva');
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Proposta 12');
		await expect.element(field('Título')).toHaveValue('Reforma da loja');
		await expect.element(field('Condições')).toHaveValue('Sinal de 50%');
		await expect.element(page.getByRole('article', { name: 'Proposta 12' })).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'orçamento 12' }))
			.toHaveAttribute('href', `/t/atelie-lume/orcamentos/${BUDGET_ID}`);
	});

	it('com mudanças por salvar, gerar o link espera e diz por quê', async () => {
		await show();
		await expect.element(button('Gerar link')).toBeEnabled();
		await field('Título').fill('Outro');
		await expect.element(button('Gerar link')).toBeDisabled();
		await expect
			.element(button('Gerar link'))
			.toHaveAccessibleDescription('Salve antes de gerar o link.');
		await field('Título').fill('Reforma da loja');
		await expect.element(button('Gerar link')).toBeEnabled();
	});

	it('gerar o link pergunta antes, e envia uma vez as revisões da página', async () => {
		await show();
		expect(await confirmed('Gerar link', 'Gerar link')).toEqual([
			'?/enviar',
			{ revision: '2', budget_revision: '3', ...CONFIRMED }
		]);
		await expect
			.element(dialog('Gerar o link da proposta?'))
			.toHaveAccessibleDescription(
				'Depois disso, textos, itens e valores não mudam mais. Para corrigir, você cria outra versão.'
			);
	});

	it('diz qual versão deixa de valer', async () => {
		await show({ version: 2, live: { version: 1, state: 'viewed' } });
		await button('Gerar link').click();
		await expect
			.element(page.getByRole('dialog'))
			.toMatchTextContent(/A versão 1 deixa de valer na hora, e o link dela para de funcionar\./);
	});

	it.each([
		[null, 'Diga até quando a proposta vale antes de gerar o link.'],
		['2020-01-01', 'Esta data já passou. Troque antes de gerar o link.']
	])('validade %s avisa sem impedir de salvar', async (valid_until, text) => {
		await show({ valid_until });
		await expect.element(page.getByLabelText('Validade')).toHaveAccessibleDescription(text);
		await expect.element(button('Salvar')).toBeEnabled();
	});

	it('depois de recarregar, valem os textos e as revisões novas', async () => {
		const { rerender } = await show();
		await rerender(await props({ title: 'Deles', revision: 7, budget_revision: 8 }));
		await expect.element(field('Título')).toHaveValue('Deles');
		await expect.element(button('Gerar link')).toBeEnabled();
		expect((await confirmed('Gerar link', 'Gerar link'))[1]).toMatchObject({
			revision: '7',
			budget_revision: '8'
		});
	});

	it('recarregar não apaga o que está sendo digitado', async () => {
		const { rerender } = await show();
		await field('Título').fill('Meu');
		await rerender(await props({ title: 'Deles', revision: 7 }));
		await expect.element(field('Título')).toHaveValue('Meu');
		await expect.element(button('Gerar link')).toBeDisabled();
	});

	it('envio recusado: o motivo no alto, a data no campo e o caminho até o orçamento', async () => {
		const refused = {
			text: 'Adicione pelo menos um item ao orçamento. A validade já passou.',
			items: true,
			date: 'A validade já passou.'
		};
		await show({}, { result: { place: 'envio', refused } });
		const alert = page.getByRole('alert');
		await expect.element(alert).toMatchTextContent(/Adicione pelo menos um item/);
		await expect
			.element(alert.getByRole('link', { name: 'Abrir o orçamento' }))
			.toHaveAttribute('href', `/t/atelie-lume/orcamentos/${BUDGET_ID}`);
		await expect.element(page.getByLabelText('Validade')).toHaveAttribute('aria-invalid', 'true');
	});

	it('outra versão aprovada: diz qual, leva até ela, e só resta excluir', async () => {
		const refused = {
			text: 'A versão 1 acabou de ser aprovada. Não dá para enviar outra.',
			approved: OTHER_ID
		};
		await show(
			{ version: 2, live: { version: 1, state: 'approved' } },
			{ result: { place: 'envio', refused } }
		);
		await expect
			.element(page.getByRole('alert').getByRole('link', { name: 'Abrir a versão aprovada' }))
			.toHaveAttribute('href', `/t/atelie-lume/propostas/${OTHER_ID}`);
		await expect.element(button('Gerar link')).toBeDisabled();
		await expect.element(button('Excluir')).toBeEnabled();
	});

	it('com o orçamento arquivado, diz o que fazer antes', async () => {
		await show({ budget_archived: true });
		await expect
			.element(button('Gerar link'))
			.toHaveAccessibleDescription('O orçamento está arquivado. Desarquive-o antes.');
	});
});

describe('PDF e logo', () => {
	const pdf = () => page.getByRole('link', { name: 'Baixar PDF', exact: true });

	it('rascunho não oferece o PDF', async () => {
		await show();
		await expect.element(page.getByRole('article', { name: 'Proposta 12' })).toBeVisible();
		expect(pdf().query()).toBeNull();
	});

	it.each(['sent', 'viewed', 'approved', 'rejected', 'expired', 'canceled'] as const)(
		'%s oferece, também para quem só lê',
		async (state) => {
			await show({ state }, { canWrite: false });
			await expect
				.element(pdf())
				.toHaveAttribute('href', `/t/atelie-lume/propostas/${PROPOSAL_ID}/pdf`);
			await expect.element(pdf()).not.toHaveAttribute('download');
		}
	);

	it('a folha mostra a logo de agora, que muda de endereço a cada troca', async () => {
		const data = await props({});
		data.data.tenant.logo_updated_at = '2026-12-29T12:00:00.5Z' as never;
		await render(Page, data);
		await expect
			.element(page.getByRole('img', { name: 'Ateliê Lume' }))
			.toHaveAttribute('src', '/api/v1/t/atelie-lume/logo?v=2026-12-29T12%3A00%3A00.5Z');
	});
});

describe('enviada', () => {
	it('mostra o aviso, o link para copiar e a folha', async () => {
		const notice = { kind: 'success', text: 'Link gerado. Copie e mande para o cliente.' };
		await show(
			{ state: 'sent', sent_at: '2026-12-24T17:30:00Z' },
			{ link: { url: URL_ }, result: { place: 'link', notice } }
		);
		await expect.element(page.getByText(notice.text)).toBeVisible();
		await expect.element(field('Link da proposta')).toHaveValue(URL_);
		await expect.element(field('Link da proposta')).toHaveAttribute('readonly');
		await expect.element(button('Copiar link')).toBeEnabled();
		expect(field('Título').query()).toBeNull();
	});

	it.each([
		[
			'Trocar link',
			'Trocar link',
			'?/trocar-link',
			'O link atual para de funcionar na hora. Você precisa mandar o novo ao cliente.'
		],
		[
			'Cancelar proposta',
			'Cancelar proposta',
			'?/cancelar',
			'O cliente não poderá mais abrir nem responder. Não dá para desfazer.'
		]
	])('%s pergunta antes', async (open, confirm, search, description) => {
		await show({ state: 'viewed' }, { link: { url: URL_ } });
		expect(await confirmed(open, confirm)).toEqual([search, CONFIRMED]);
		await expect.element(page.getByRole('dialog')).toHaveAccessibleDescription(description);
	});

	it.each([
		['Marcar como aprovada', 'approved', 'Registrar como aprovada?', 'Registrar aprovação'],
		['Marcar como recusada', 'rejected', 'Registrar como recusada?', 'Registrar recusa']
	])('%s leva a observação e diz de quem é a resposta', async (open, decision, title, confirm) => {
		await show({ state: 'sent' }, { link: { url: URL_ } });
		await field('Observação').fill('Respondeu por telefone');
		expect(await confirmed(open, confirm)).toEqual([
			'?/responder',
			{ decision, note: 'Respondeu por telefone', ...CONFIRMED }
		]);
		await expect
			.element(dialog(title))
			.toHaveAccessibleDescription(
				'Fica registrado que foi você, e não o cliente, quem marcou. Não dá para desfazer.'
			);
	});
});

describe('sem JavaScript, a página pergunta', () => {
	it.each([
		[
			'enviar',
			{},
			'Gerar o link da proposta?',
			'Gerar link',
			{ revision: '2', budget_revision: '3' }
		],
		['excluir', {}, 'Excluir este rascunho?', 'Excluir rascunho', {}],
		['trocar-link', { state: 'sent' }, 'Trocar o link?', 'Trocar link', {}],
		['cancelar', { state: 'sent' }, 'Cancelar a proposta?', 'Cancelar proposta', {}],
		[
			'responder',
			{ state: 'sent' },
			'Registrar como recusada?',
			'Registrar recusa',
			{ decision: 'rejected', note: 'Achou caro' }
		]
	] as const)('%s', async (confirming, changes, title, label, fields) => {
		await show(changes, {
			link: { url: URL_ },
			result: { place: 'proposta', confirming, typed: { decision: 'rejected', note: 'Achou caro' } }
		});
		const alert = page.getByRole('alert');
		await expect.element(alert).toMatchTextContent(title);
		const form = alert.getByRole('button', { name: label }).element().closest('form')!;
		expect(form.getAttribute('action')).toBe(`?/${confirming}`);
		expect(Object.fromEntries(new FormData(form))).toEqual({ ...fields, ...CONFIRMED });
		await expect
			.element(alert.getByRole('link', { name: 'Voltar' }))
			.toHaveAttribute('href', `/t/atelie-lume/propostas/${PROPOSAL_ID}`);
	});
});

it('sem JavaScript, o orçamento mudou entre a conferência e a pergunta: confirma o que foi visto', async () => {
	const seen = { revision: '2', budget_revision: '3' };
	await show(
		{ state: 'draft', revision: 2, budget_revision: 9 },
		{ result: { place: 'proposta', confirming: 'enviar', seen } }
	);
	await expect
		.element(page.getByRole('alert'))
		.toMatchTextContent('O que você digitou no rascunho e não salvou não vai na proposta.');
	const form = page.getByRole('alert').getByRole('button', { name: 'Gerar link' }).element();
	expect(Object.fromEntries(new FormData(form.closest('form')!))).toEqual({
		...seen,
		...CONFIRMED
	});
});

describe('encerrada', () => {
	it('respondida pelo cliente: quem, quando e o motivo', async () => {
		await show(
			{ state: 'rejected', answer: answer({ decision: 'rejected', note: 'Ficou caro' }) },
			{ next: { draft: null } }
		);
		await expect
			.element(page.getByText('Recusada pelo link por Maria Souza em 25/12/2026 14:30.'))
			.toBeVisible();
		await expect.element(page.getByText('Ficou caro')).toBeVisible();
		await expect.element(button('Criar nova versão')).toBeEnabled();
		expect(button('Cancelar proposta').query()).toBeNull();
		expect(button('Marcar como aprovada').query()).toBeNull();
	});

	it('registrada pela empresa: nunca parece resposta do cliente', async () => {
		const { container } = await show({
			state: 'approved',
			answer: answer({ by_client: false, name: 'Ana Lima' }),
			events: [{ type: 'approved', by: 'Ana Lima', at: '2026-12-25T17:30:00Z' }]
		});
		await expect
			.element(page.getByText(/Resposta registrada por Ana Lima em 25\/12\/2026 14:30\./))
			.toBeVisible();
		expect(container.textContent).not.toMatch(/cliente aprovou|pelo link por/i);
		expect(button('Criar nova versão').query()).toBeNull();
	});

	it('com um rascunho já aberto, leva até ele', async () => {
		await show({ state: 'canceled' }, { next: { draft: OTHER_ID } });
		await expect
			.element(page.getByRole('link', { name: 'Abrir rascunho' }))
			.toHaveAttribute('href', `/t/atelie-lume/propostas/${OTHER_ID}`);
		expect(button('Criar nova versão').query()).toBeNull();
	});
});

describe('quem só lê', () => {
	it.each(['draft', 'sent', 'approved', 'canceled'] as const)(
		'%s: vê a folha e o histórico, sem link nem formulário',
		async (state) => {
			const { container } = await show(
				{ state, events: [{ type: 'sent', by: 'Ana Lima', at: '2026-12-24T17:30:00Z' }] },
				{ canWrite: false }
			);
			await expect.element(page.getByRole('article', { name: 'Proposta 12' })).toBeVisible();
			await expect.element(page.getByText('Ana Lima enviou a proposta.')).toBeVisible();
			expect(container.querySelector('form, button, input, textarea')).toBeNull();
			expect(container.innerHTML).not.toContain('/p/');
		}
	);
});

it('cabe em 375 px com os maiores textos', async () => {
	await page.viewport(375, 800);
	const long = 'W'.repeat(120);
	const { container } = await show(
		{ state: 'sent', title: long, customer: { id: OTHER_ID, name: long, archived: false } },
		{ link: { url: URL_ + long } }
	);
	await expect.element(button('Copiar link')).toBeVisible();
	expect(container.scrollWidth).toBeLessThanOrEqual(375);
});
