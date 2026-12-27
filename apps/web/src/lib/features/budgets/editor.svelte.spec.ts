import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { clearTabDrafts, tabDraft } from '#lib/utils/tab-draft.js';
import { answerApi, refusalOf, type ApiRequest } from '../../../test/api.js';
import { BUDGET_ID, budget, CATALOG_ID, item } from './budget.fixture.js';
import type { BudgetDetails } from './budget.js';
import { createEditor } from './editor.svelte.js';

const OWNER = 'ana@exemplo.com';
const PATH = `/api/v1/t/lume/budgets/${BUDGET_ID}`;
const three = () =>
	budget({
		items: ['A', 'B', 'C'].map((name) => item({ name })),
		subtotal: '135.00',
		total: '135.00'
	});

let open: { destroy(): void }[] = [];
function edit(saved: BudgetDetails = budget(), owner = OWNER) {
	const onsaved = vi.fn();
	const editor = createEditor(saved, owner, { slug: 'lume', onsaved });
	open.push(editor);
	return Object.assign(editor, { onsaved });
}
const isPreview = ({ url }: ApiRequest) => url.endsWith('/preview');
const totals = (lines: string[], total = '1.00') => ({
	lines,
	subtotal: total,
	discount_total: '0.00',
	total
});
const names = (editor: ReturnType<typeof edit>) => editor.rows.map(({ name }) => name);

/** Resposta que só chega quando o teste manda. */
function held() {
	const { promise: answer, resolve: release } = Promise.withResolvers<unknown>();
	return { answer, release };
}

beforeEach(() => sessionStorage.clear());
afterEach(() => {
	for (const editor of open) editor.destroy();
	open = [];
	vi.restoreAllMocks();
});

describe('itens', () => {
	it('do catálogo copia nome, descrição, unidade e preço, com quantidade 1', () => {
		const editor = edit();
		editor.add({
			id: CATALOG_ID,
			name: 'Tinta',
			description: 'Branca',
			unit: 'l',
			unit_price: '34.90'
		});
		expect(editor.rows[1]).toMatchObject({
			catalog_item_id: CATALOG_ID,
			name: 'Tinta',
			description: 'Branca',
			unit: 'l',
			quantity: '1',
			unit_price: '34.90',
			discount_value: ''
		});
		expect(editor.dirty).toBe(true);
	});

	it('avulso começa vazio, em "un"', () => {
		const editor = edit();
		editor.add();
		expect(editor.rows[1]).toMatchObject({ catalog_item_id: null, name: '', unit: 'un' });
	});

	it('o 201º não entra', () => {
		const editor = edit(budget({ items: Array.from({ length: 200 }, () => item()) }));
		expect(editor.full).toBe(true);
		editor.add();
		expect(editor.rows).toHaveLength(200);
	});

	it('mover troca de lugar, e as pontas não passam do fim', () => {
		const editor = edit(three());
		editor.move(editor.rows[0].key, 1);
		expect(names(editor)).toEqual(['B', 'A', 'C']);
		editor.move(editor.rows[0].key, -1);
		editor.move(editor.rows[2].key, 1);
		expect(names(editor)).toEqual(['B', 'A', 'C']);
	});

	it('voltar ao que estava salvo deixa de ser mudança', () => {
		const editor = edit(three());
		const [{ key }] = editor.rows;
		editor.move(key, 1);
		expect(editor.dirty).toBe(true);
		editor.move(key, -1);
		expect(editor.dirty).toBe(false);
	});
});

describe('totais', () => {
	it('abrir não pede nada: os totais já vieram', async () => {
		const requests = answerApi(() => totals(['1.00']));
		const editor = edit();
		await new Promise((resolve) => setTimeout(resolve, 400));
		expect(requests).toEqual([]);
		expect(editor.totals).toMatchObject({ total: '45.00', fresh: true, note: '' });
		expect(editor.lineTotal(editor.rows[0].key)).toBe('45.00');
	});

	it('pede só os números, já como decimais', async () => {
		const requests = answerApi(() => totals(['67.50'], '62.44'));
		const editor = edit();
		editor.rows[0].quantity = '1,5';
		editor.form.discount_value = '7,5';
		await expect.poll(() => editor.totals.total).toBe('62.44');
		expect(editor.totals.fresh).toBe(true);
		expect(requests).toEqual([
			{
				method: 'POST',
				url: '/api/v1/t/lume/budgets/preview',
				body: {
					items: [{ quantity: '1.5', unit_price: '45.00', discount: null }],
					discount: { kind: 'percent', value: '7.50' }
				}
			}
		]);
	});

	it('com um número pela metade não pede, e diz qual item falta', async () => {
		const requests = answerApi(() => totals([]));
		const editor = edit(three());
		editor.rows[2].quantity = '';
		await expect.poll(() => editor.totals.fresh).toBe(false);
		expect(editor.totals.note).toBe('Complete o item 3 para atualizar o total.');
		await new Promise((resolve) => setTimeout(resolve, 400));
		expect(requests).toEqual([]);
	});

	// A resposta vem na ordem de quando foi pedida.
	it('mover com a prévia no ar: o total segue o item, e não a posição', async () => {
		const first = held();
		const requests = answerApi(({ body }) => {
			const { items } = body as { items: { quantity: string }[] };
			if (requests.length === 1) return first.answer;
			return totals(items.map(({ quantity }) => (quantity === '2' ? '90.00' : '45.00')));
		});
		const editor = edit(three());
		const seen = () => editor.rows.map((row) => [row.name, editor.lineTotal(row.key)]);
		const { key } = editor.rows[0];
		editor.rows[0].quantity = '2';
		await expect.poll(() => requests.length).toBe(1);
		editor.move(key, 1);
		first.release(totals(['90.00', '45.00', '45.00']));
		// Enquanto isso, só vale o total certo ou nenhum.
		expect(seen()).not.toContainEqual(['B', '90.00']);
		await expect.poll(() => editor.totals.fresh).toBe(true);
		expect(seen()).toEqual([
			['B', '45.00'],
			['A', '90.00'],
			['C', '45.00']
		]);
	});

	it('mover leva junto o total que já estava na tela', () => {
		const items = ['10.00', '20.00', '30.00'].map((total) =>
			item({ name: `De ${total}`, unit_price: total, total })
		);
		const editor = edit(budget({ items, subtotal: '60.00', total: '60.00' }));
		editor.move(editor.rows[0].key, 1);
		expect(editor.rows.map((row) => [row.name, editor.lineTotal(row.key)])).toEqual([
			['De 20.00', '20.00'],
			['De 10.00', '10.00'],
			['De 30.00', '30.00']
		]);
	});

	it('total acima do limite: diz por que não há total', async () => {
		const message = 'O total passa do limite.';
		answerApi(() =>
			refusalOf(422, 'validation', [{ field: 'total', code: 'total_too_large', message }])
		);
		const editor = edit();
		editor.rows[0].quantity = '2';
		await expect.poll(() => editor.totals.note).toBe(message);
	});

	it('com a sessão vencida, a prévia não promete que dá para salvar', async () => {
		answerApi(() => refusalOf(401, 'unauthenticated'));
		const editor = edit();
		editor.rows[0].quantity = '2';
		await expect
			.poll(() => editor.totals.note)
			.toBe('Sua sessão terminou. Salve para entrar de novo: o que você digitou não se perde.');
	});

	it('desconto maior que o subtotal: o erro fica no desconto, e corrigir o tira', async () => {
		const message = 'O desconto é maior que o valor.';
		answerApi(({ body }) =>
			(body as { discount: unknown }).discount
				? refusalOf(422, 'validation', [{ field: 'discount', code: 'discount_too_large', message }])
				: totals(['45.00'], '45.00')
		);
		const editor = edit(
			budget({ items: [item(), item()], discount: { kind: 'amount', value: '50.00' } })
		);
		editor.remove(editor.rows[1].key);
		await expect.poll(() => editor.error('discount')).toBe(message);
		expect(editor.rows).toHaveLength(1);
		editor.form.discount_value = '';
		await expect.poll(() => editor.error('discount')).toBeUndefined();
	});

	it('com a prévia fora do ar dá para salvar', async () => {
		answerApi((request) =>
			isPreview(request) ? refusalOf(503, 'overloaded') : budget({ title: 'Outro', revision: 4 })
		);
		const editor = edit();
		editor.form.title = 'Outro';
		editor.rows[0].quantity = '1,0';
		editor.rows[0].quantity = '2';
		await expect.poll(() => editor.totals.note).toMatch(/Dá para salvar mesmo assim/);
		await editor.save();
		expect(editor.onsaved).toHaveBeenCalledOnce();
	});
});

describe('salvar', () => {
	it('envia tudo com a revisão, e a nova passa a valer', async () => {
		const requests = answerApi(() => budget({ title: 'Outro', revision: 4 }));
		const editor = edit();
		editor.form.title = ' Outro ';
		await editor.save();
		expect(requests).toEqual([
			{
				method: 'PUT',
				url: PATH,
				body: {
					revision: 3,
					budget: {
						customer_id: editor.form.customer_id,
						title: 'Outro',
						notes: null,
						valid_until: null,
						discount: null,
						items: [
							{
								catalog_item_id: null,
								name: 'Lente',
								description: null,
								unit: 'un',
								quantity: '1',
								unit_price: '45.00',
								discount: null
							}
						]
					}
				}
			}
		]);
		expect(editor.form.title).toBe('Outro');
		expect(editor.dirty).toBe(false);
		editor.form.title = 'Mais um';
		await editor.save();
		expect(requests[1].body).toMatchObject({ revision: 4 });
	});

	it('o que foi digitado durante o envio continua na tela e por salvar', async () => {
		const reply = held();
		answerApi((request) => (isPreview(request) ? totals(['45.00', '1.00']) : reply.answer));
		const editor = edit();
		editor.form.title = 'Outro';
		const saving = editor.save();
		expect(editor.saving).toBe(true);
		editor.form.title = 'Outro melhor';
		editor.rows[0].name = 'Lente fina';
		editor.add();
		reply.release(budget({ title: 'Outro', revision: 4 }));
		await saving;
		expect(editor.form.title).toBe('Outro melhor');
		expect(names(editor)).toEqual(['Lente fina', '']);
		expect(editor.dirty).toBe(true);
	});

	it('uma linha removida durante o envio não volta', async () => {
		const reply = held();
		answerApi((request) => (isPreview(request) ? totals(['45.00']) : reply.answer));
		const editor = edit(three());
		editor.form.title = 'Outro';
		const saving = editor.save();
		editor.remove(editor.rows[0].key);
		reply.release({ ...three(), title: 'Outro', revision: 4 });
		await saving;
		expect(names(editor)).toEqual(['B', 'C']);
		expect(editor.dirty).toBe(true);
	});

	it('pedir duas vezes envia uma', async () => {
		const requests = answerApi(() => budget({ title: 'Outro', revision: 4 }));
		const editor = edit();
		editor.form.title = 'Outro';
		await Promise.all([editor.save(), editor.save()]);
		expect(requests).toHaveLength(1);
	});

	it('o que está errado nem sai: diz o item, leva até o campo e some ao corrigir', async () => {
		const requests = answerApi(() => totals([]));
		const editor = edit(three());
		const { key } = editor.rows[1];
		editor.rows[1].name = ' ';
		await editor.save();
		expect(requests).toEqual([]);
		expect(editor.message).toEqual({ kind: 'error', text: 'Confira o item 2: Informe o nome.' });
		expect(editor.focus).toEqual({ key, field: 'name' });
		expect(editor.error('name', key)).toBe('Informe o nome.');
		editor.rows[1].name = 'B';
		expect(editor.error('name', key)).toBeUndefined();
	});

	it('o erro da API acompanha a linha, mesmo que ela tenha mudado de lugar', async () => {
		const reply = held();
		answerApi((request) => (isPreview(request) ? totals(['1.00', '1.00', '1.00']) : reply.answer));
		const editor = edit(three());
		editor.form.title = 'Outro';
		const { key } = editor.rows[0];
		const saving = editor.save();
		editor.move(key, 1);
		reply.release(
			refusalOf(422, 'validation', [
				{ field: 'items.0.unit', code: 'invalid_characters', message: 'Use só letras.' }
			])
		);
		await saving;
		expect(editor.error('unit', key)).toBe('Use só letras.');
		expect(editor.message).toMatchObject({ text: 'Confira o item 2: Use só letras.' });
	});

	it('item que saiu do catálogo vira avulso, e salvar de novo funciona', async () => {
		const requests = answerApi(() =>
			requests.length === 1
				? refusalOf(422, 'validation', [
						{ field: 'items.0.catalog_item_id', code: 'unknown', message: 'x' }
					])
				: budget({ title: 'Outro', revision: 4 })
		);
		const editor = edit(budget({ items: [item({ catalog_item_id: CATALOG_ID })] }));
		editor.form.title = 'Outro';
		await editor.save();
		expect(editor.message).toEqual({
			kind: 'error',
			text: 'O item 1 saiu do catálogo e agora é avulso. Nada mais mudou nele: salve de novo.'
		});
		await editor.save();
		expect(requests[1].body).toMatchObject({ budget: { items: [{ catalog_item_id: null }] } });
		expect(editor.dirty).toBe(false);
	});

	it('alguém salvou antes: mostra o que mudou, mantém o digitado e salvar de novo substitui', async () => {
		const theirs = { ...three(), revision: 7 };
		const requests = answerApi(({ method, body }) => {
			if (method === 'GET') return theirs;
			const { revision } = body as { revision: number };
			return revision === 7 ? budget({ title: 'Meu', revision: 8 }) : refusalOf(409, 'stale');
		});
		const editor = edit();
		editor.form.title = 'Meu';
		await editor.save();
		expect(editor.message).toEqual({
			kind: 'stale',
			changes: [
				{ label: 'Título', value: 'Reforma da loja' },
				{ label: 'Itens', value: expect.stringMatching(/^3 itens, R\$\s135,00$/) as string }
			]
		});
		expect(editor.form.title).toBe('Meu');
		await editor.save();
		expect(requests.at(-1)?.body).toMatchObject({ revision: 7, budget: { title: 'Meu' } });
		expect(editor.message).toBeUndefined();
		expect(editor.dirty).toBe(false);
	});

	it('gravou, mas a resposta se perdeu: salvar de novo não acusa outra pessoa', async () => {
		const mine = budget({ title: 'Meu', revision: 4 });
		answerApi(({ method }) => (method === 'GET' ? mine : refusalOf(409, 'stale')));
		const editor = edit();
		editor.form.title = 'Meu';
		await editor.save();
		expect(editor.message).toBeUndefined();
		expect(editor.dirty).toBe(false);
		expect(editor.onsaved).toHaveBeenCalledOnce();
	});

	it('a resposta se perdeu e a pessoa continuou digitando: não acusa ninguém e salva tudo', async () => {
		const puts: { revision: number; budget: { title: string } }[] = [];
		let stored = budget();
		answerApi(({ method, body }) => {
			if (method === 'GET') return stored;
			const put = body as (typeof puts)[number];
			puts.push(put);
			if (put.revision !== stored.revision) return refusalOf(409, 'stale');
			stored = budget({ title: put.budget.title, revision: stored.revision + 1 });
			if (puts.length === 1) throw new TypeError('sem internet');
			return stored;
		});
		const editor = edit();
		editor.form.title = 'Primeiro';
		await editor.save();
		expect(editor.message).toMatchObject({ kind: 'error' });
		editor.form.title = 'Segundo';
		await editor.save();
		expect(editor.message).toBeUndefined();
		expect(editor.dirty).toBe(false);
		expect(stored).toMatchObject({ title: 'Segundo', revision: 5 });
		expect(editor.onsaved).toHaveBeenCalledOnce();
	});

	it.each([
		[() => refusalOf(401, 'unauthenticated'), { kind: 'signed-out' }],
		[() => Promise.reject(new TypeError('sem internet')), { kind: 'error' }]
	])('sem sessão ou sem internet, nada se perde', async (answer, message) => {
		answerApi(answer);
		const editor = edit();
		editor.form.title = 'Meu';
		await editor.save();
		expect(editor.message).toMatchObject(message);
		expect(editor.form.title).toBe('Meu');
		expect(editor.dirty).toBe(true);
		expect(editor.saving).toBe(false);
	});

	it('aprovado enquanto a pessoa editava: diz isso e mantém o digitado', async () => {
		answerApi(() => refusalOf(409, 'already-approved'));
		const editor = edit();
		editor.form.title = 'Meu';
		await editor.save();
		expect(editor.message).toMatchObject({ kind: 'approved' });
		expect(editor.form.title).toBe('Meu');
		expect(editor.dirty).toBe(true);
	});

	it.each([
		['com menos itens', []],
		['com os mesmos itens', three().items]
	])('aprovado no meio do salvamento, %s: não diz que salvou', async (_, items) => {
		// A gravação passou, mas o que volta é o que o cliente aprovou.
		answerApi((request) =>
			isPreview(request)
				? totals(['1.00', '1.00', '1.00'])
				: budget({ items, revision: 4, state: 'approved', locked: true })
		);
		const editor = edit(three());
		editor.form.title = 'Meu';
		await editor.save();
		expect(editor.message).toMatchObject({
			kind: 'approved',
			text: 'Uma proposta deste orçamento já foi aprovada. Para mudar algo, duplique o orçamento.'
		});
		expect([editor.saving, editor.form.title, editor.dirty]).toEqual([false, 'Meu', true]);
		expect(names(editor)).toEqual(['A', 'B', 'C']);
		expect(editor.onsaved).not.toHaveBeenCalled();
	});
});

describe('cópia na aba', () => {
	const stored = () => sessionStorage.length;
	const typeAndLeave = async (title = 'Meu') => {
		const editor = edit();
		editor.form.title = title;
		await expect.poll(stored).toBe(1);
		editor.destroy();
	};

	it('volta para a tela, e descartar traz o que está salvo', async () => {
		await typeAndLeave();
		const editor = edit();
		expect(editor.recovered).toBe(true);
		expect(editor.form.title).toBe('Meu');
		expect(editor.message).toBeUndefined();
		editor.discard();
		expect(editor.form.title).toBe('Reforma da loja');
		expect([editor.recovered, editor.dirty, stored()]).toEqual([false, false, 0]);
	});

	it('igual ao que está salvo, some sem dizer nada', async () => {
		await typeAndLeave();
		const editor = edit(budget({ title: 'Meu', revision: 4 }));
		expect([editor.recovered, editor.message, stored()]).toEqual([false, undefined, 0]);
	});

	it('se alguém salvou enquanto isso, avisa', async () => {
		await typeAndLeave();
		const editor = edit(budget({ title: 'Deles', revision: 4 }));
		expect(editor.form.title).toBe('Meu');
		expect(editor.message).toEqual({
			kind: 'stale',
			changes: [{ label: 'Título', value: 'Deles' }]
		});
	});

	it('recarregar depois do aviso de conflito não apaga o aviso', async () => {
		const theirs = budget({ title: 'Deles', revision: 7 });
		answerApi(({ method }) => (method === 'GET' ? theirs : refusalOf(409, 'stale')));
		const warning = { kind: 'stale', changes: [{ label: 'Título', value: 'Deles' }] };
		const first = edit();
		first.form.title = 'Meu';
		await first.save();
		expect(first.message).toEqual(warning);
		first.destroy();

		const second = edit(theirs);
		expect(second.message).toEqual(warning);
		second.form.title = 'Meu, corrigido';
		second.destroy();

		const third = edit(theirs);
		expect(third.form.title).toBe('Meu, corrigido');
		expect(third.message).toEqual(warning);
		third.discard();
		third.form.title = 'Outro começo';
		third.destroy();
		expect(edit(theirs).message).toBeUndefined();
	});

	it('gravou, a resposta se perdeu e a página recarregou: não acusa ninguém', async () => {
		answerApi(() => Promise.reject(new TypeError('sem internet')));
		const editor = edit();
		editor.form.title = 'Primeiro';
		await editor.save();
		editor.form.title = 'Segundo';
		editor.destroy();
		const again = edit(budget({ title: 'Primeiro', revision: 4 }));
		expect([again.form.title, again.recovered, again.message]).toEqual([
			'Segundo',
			true,
			undefined
		]);
	});

	it('com o cliente preso, volta com o cliente salvo e o resto do que foi digitado', () => {
		const first = edit();
		first.chooseCustomer({ id: CATALOG_ID, name: 'Outro' });
		first.form.title = 'Meu';
		first.destroy();
		const again = edit(budget({ customer_locked: true }));
		expect(again.form).toMatchObject({ title: 'Meu', customer_id: budget().customer.id });
		expect(again.customer).toBe('Ótica Central');
	});

	it('com outra conta, nada volta, e a cópia some', async () => {
		await typeAndLeave();
		const editor = edit(budget(), 'bia@exemplo.com');
		expect([editor.form.title, editor.recovered, stored()]).toEqual(['Reforma da loja', false, 0]);
	});

	it('esconder a página guarda na hora', () => {
		const editor = edit();
		editor.form.title = 'Meu';
		window.dispatchEvent(new PageTransitionEvent('pagehide'));
		expect(stored()).toBe(1);
	});

	it('sair da conta logo depois de digitar não deixa cópia; desistir de sair volta a guardar', () => {
		const editor = edit();
		editor.form.title = 'Meu';
		clearTabDrafts();
		window.dispatchEvent(new PageTransitionEvent('pagehide'));
		expect(stored()).toBe(0);

		// A pergunta do navegador deixa ficar na página.
		window.dispatchEvent(new InputEvent('input'));
		editor.form.title = 'Meu de novo';
		window.dispatchEvent(new PageTransitionEvent('pagehide'));
		expect(stored()).toBe(1);
	});

	it('salvar apaga a cópia', async () => {
		answerApi(() => budget({ title: 'Meu', revision: 4 }));
		const editor = edit();
		editor.form.title = 'Meu';
		await expect.poll(stored).toBe(1);
		await editor.save();
		await expect.poll(stored).toBe(0);
	});

	it.each([{}, { revision: 3 }, { revision: 3, data: { title: 'x', items: [{}] } }, 'texto'])(
		'conteúdo estragado é ignorado: %j',
		(value) => {
			tabDraft(`orcamento:${BUDGET_ID}`, OWNER).write(value);
			const editor = edit();
			expect([editor.form.title, editor.recovered]).toEqual(['Reforma da loja', false]);
		}
	);
});
