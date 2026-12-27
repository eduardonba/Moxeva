import type { BeforeNavigate } from '$app/navigation';
import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { answerApi, refusalOf, type ApiRequest } from '../../../test/api.js';
import { budget, BUDGET_ID, CATALOG_ID, item } from './budget.fixture.js';
import type { BudgetDetails } from './budget.js';
import BudgetEditor from './BudgetEditor.svelte';

const navigation = vi.hoisted(() => ({
	guard: undefined as ((navigation: unknown) => void) | undefined,
	goto: vi.fn()
}));
vi.mock('$app/navigation', () => ({
	beforeNavigate: (guard: (navigation: unknown) => void) => (navigation.guard = guard),
	goto: navigation.goto
}));

const HERE = `/t/lume/orcamentos/${BUDGET_ID}`;
const SIGN_IN = `/entrar?voltar=${encodeURIComponent(HERE)}`;

const show = (saved: BudgetDetails = budget()) =>
	render(BudgetEditor, {
		budget: saved,
		slug: 'lume',
		owner: 'ana@exemplo.com',
		signInHref: SIGN_IN,
		onsaved: vi.fn()
	});
const named = (...names: string[]) => names.map((name) => item({ name }));
const button = (name: string | RegExp) => page.getByRole('button', { name, exact: true });
const field = (name: string) => page.getByRole('textbox', { name, exact: true });
const row = (position: number) =>
	page.getByRole('group', { name: `Item ${position}:`, exact: false });
const summary = () => page.getByRole('region', { name: 'Total e salvar' });
const reais = (value: string) => `R$ ${value}`;
const isPreview = ({ url }: ApiRequest) => url.endsWith('/preview');

beforeEach(() => sessionStorage.clear());
afterEach(() => {
	vi.restoreAllMocks();
	navigation.goto.mockReset();
});

describe('BudgetEditor', () => {
	it('mostra os totais da API, sem calcular nada', async () => {
		answerApi(() => ({
			lines: ['45.00', '34.90', '0.13'],
			subtotal: '80.03',
			discount_total: '6.00',
			total: '74.03'
		}));
		await show(budget({ items: named('A', 'B', 'C') }));
		await summary().getByRole('textbox', { name: 'Desconto geral' }).fill('7,5');
		for (const value of ['80,03', '6,00', '74,03']) {
			await expect.element(summary().getByText(reais(value), { exact: true })).toBeVisible();
		}
		await expect.element(row(3).getByText(reais('0,13'), { exact: true })).toBeVisible();
	});

	it('adiciona do catálogo e avulso, e o foco vai para o que falta preencher', async () => {
		answerApi((request) =>
			isPreview(request)
				? { lines: ['45.00', '34.90'], subtotal: '79.90', discount_total: '0.00', total: '79.90' }
				: {
						items: [
							{
								id: CATALOG_ID,
								name: 'Tinta',
								code: null,
								description: null,
								unit: 'l',
								unit_price: '34.90'
							}
						],
						page: 1,
						page_size: 25,
						total: 1
					}
		);
		await show();
		await page.getByRole('combobox', { name: 'Adicionar do catálogo' }).click();
		await page.getByRole('option', { name: /Tinta/ }).click();
		await expect.element(row(2).getByRole('textbox', { name: 'Preço' })).toHaveValue('34,90');
		await expect.element(row(2).getByRole('textbox', { name: 'Quantidade' })).toHaveFocus();
		await button('Adicionar item avulso').click();
		await expect.element(field('Nome do item 3')).toHaveFocus();
		await expect.element(row(3).getByRole('textbox', { name: 'Unidade' })).toHaveValue('un');
	});

	it('com 200 itens, explica no lugar de adicionar', async () => {
		await show(budget({ items: Array.from({ length: 200 }, () => item()) }));
		await expect.element(page.getByText(/no máximo 200 itens/)).toBeVisible();
		expect(button('Adicionar item avulso').query()).toBeNull();
	}, 60_000);

	it('ao mover, o foco acompanha o item e o leitor de tela ouve a posição', async () => {
		answerApi(() => refusalOf(503, 'overloaded'));
		await show(budget({ items: named('A', 'B', 'C') }));
		await expect.element(button('Subir A')).toBeDisabled();
		await expect.element(button('Descer C')).toBeDisabled();
		await button('Descer A').click();
		await expect.element(row(2).getByRole('textbox', { name: 'Nome do item 2' })).toHaveValue('A');
		await expect.element(button('Descer A')).toHaveFocus();
		await expect.element(page.getByText('A agora é o 2 de 3.')).toBeInTheDocument();
		// No fim, o botão usado fica desativado.
		await userEvent.keyboard('{Enter}');
		await expect.element(button('Subir A')).toHaveFocus();
	});

	it('ao remover, o foco vai para o seguinte ou para adicionar', async () => {
		answerApi(() => refusalOf(503, 'overloaded'));
		await show(budget({ items: named('A', 'B') }));
		await button('Remover A').click();
		await expect.element(field('Nome do item 1')).toHaveFocus();
		await expect.element(field('Nome do item 1')).toHaveValue('B');
		await button('Remover B').click();
		await expect.element(button('Adicionar item avulso')).toHaveFocus();
	});

	it('salva, confirma e volta a dizer que está tudo salvo', async () => {
		const requests = answerApi(() => budget({ title: 'Outro', revision: 4 }));
		await show();
		await expect.element(button('Salvar')).toBeDisabled();
		await field('Título').fill('Outro');
		await expect.element(page.getByText('Há mudanças por salvar.')).toBeVisible();
		await button('Salvar').click();
		await expect.element(page.getByText('Tudo salvo.')).toBeVisible();
		expect(requests.map(({ method }) => method)).toEqual(['PUT']);
	});

	it('um erro num item leva até o campo e diz qual é', async () => {
		answerApi((request) =>
			isPreview(request)
				? refusalOf(503, 'overloaded')
				: refusalOf(422, 'validation', [
						{ field: 'items.36.unit', code: 'too_long', message: 'Use no máximo 12 caracteres.' }
					])
		);
		await show(budget({ items: Array.from({ length: 40 }, () => item()) }));
		await field('Título').fill('Outro');
		await button('Salvar').click();
		await expect
			.element(page.getByRole('alert'))
			.toMatchTextContent(/Confira o item 37: Use no máximo/);
		const unit = row(37).getByRole('textbox', { name: 'Unidade' });
		await expect.element(unit).toHaveFocus();
		await expect.element(unit).toHaveAccessibleDescription('Use no máximo 12 caracteres.');
	}, 60_000);

	it('quantidade com ponto explica a vírgula, só ao sair do campo', async () => {
		await show();
		const quantity = row(1).getByRole('textbox', { name: 'Quantidade' });
		await quantity.fill('1.5');
		await expect.element(quantity).not.toHaveAttribute('aria-invalid');
		await expect.element(page.getByText('Complete o item 1 para atualizar o total.')).toBeVisible();
		await userEvent.tab();
		await expect.element(quantity).toHaveAccessibleDescription('Use vírgula: 1,5.');
		await expect.element(quantity).toHaveAttribute('aria-invalid', 'true');
	});

	it('edição simultânea mostra o que está salvo de diferente', async () => {
		answerApi(({ method }) =>
			method === 'GET' ? budget({ title: 'Deles', revision: 9 }) : refusalOf(409, 'stale')
		);
		await show();
		await field('Título').fill('Meu');
		await button('Salvar').click();
		const alert = page.getByRole('alert');
		await expect.element(alert).toMatchTextContent(/Alguém salvou este orçamento enquanto você/);
		await expect.element(alert).toMatchTextContent(/Título\s*Deles/);
		await expect.element(field('Título')).toHaveValue('Meu');
	});

	it('sessão vencida leva a entrar de novo e voltar para cá', async () => {
		answerApi(() => refusalOf(401, 'unauthenticated'));
		await show();
		await field('Título').fill('Meu');
		await button('Salvar').click();
		await expect
			.element(page.getByRole('link', { name: 'Entrar de novo' }))
			.toHaveAttribute('href', SIGN_IN);
	});

	it('o que não foi salvo volta, com como descartar', async () => {
		const first = await show();
		await field('Título').fill('Meu');
		await first.unmount();
		await show();
		await expect.element(page.getByText('Recuperamos o que você não tinha salvado.')).toBeVisible();
		await expect.element(field('Título')).toHaveValue('Meu');
		await button('Descartar').click();
		await expect.element(field('Título')).toHaveValue('Reforma da loja');
		await expect.element(button('Descartar')).not.toBeInTheDocument();
	});

	it('depois do primeiro envio, o cliente vira texto e diz por quê', async () => {
		await show(budget({ customer_locked: true }));
		await expect.element(page.getByText('Ótica Central')).toBeVisible();
		await expect
			.element(page.getByText('O cliente não muda depois do primeiro envio.'))
			.toBeVisible();
		expect(page.getByRole('combobox', { name: 'Cliente' }).query()).toBeNull();
	});

	it('data passada avisa, sem impedir de salvar', async () => {
		answerApi(() => budget({ valid_until: '2020-01-31', revision: 4 }));
		await show();
		const validity = page.getByLabelText('Validade');
		await validity.fill('2020-01-31');
		await expect.element(validity).toHaveAccessibleDescription('Esta data já passou.');
		await button('Salvar').click();
		await expect.element(page.getByText('Tudo salvo.')).toBeVisible();
	});

	it('as observações dizem que vão para o PDF', async () => {
		await show();
		await expect
			.element(field('Observações'))
			.toHaveAccessibleDescription('Vão aparecer no PDF do orçamento.');
	});

	// Com a barra lateral e o resumo ao lado, sobram uns 400 px para os itens.
	it.each([
		[1024, 720],
		[1280, 976],
		[375, 343]
	])(
		'numa tela de %i px, preço e desconto do item mostram o que se digita',
		async (width, area) => {
			await page.viewport(width, 800);
			document.body.style.width = `${area}px`;
			onTestFinished(() => void document.body.removeAttribute('style'));
			await show();
			for (const name of ['Preço', 'Desconto']) {
				const input = row(1).getByRole('textbox', { name }).element();
				const { paddingLeft, paddingRight } = getComputedStyle(input);
				const { width: outer } = input.getBoundingClientRect();
				const room = outer - parseFloat(paddingLeft) - parseFloat(paddingRight);
				expect(room, name).toBeGreaterThanOrEqual(75);
			}
		}
	);

	it('cabe em 375 px com os maiores textos e valores', async () => {
		await page.viewport(375, 800);
		const long = 'W'.repeat(120);
		const { container } = await show(
			budget({
				title: long,
				customer: { ...budget().customer, name: long },
				items: [
					item({
						name: long,
						description: 'W'.repeat(500),
						quantity: '999999999.999',
						unit_price: '999999999999.99',
						total: '999999999999.99'
					})
				],
				subtotal: '999999999999.99',
				total: '999999999999.99'
			})
		);
		await expect.element(button('Salvar')).toBeInTheDocument();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});

describe('sair com mudanças por salvar', () => {
	const go = (type: BeforeNavigate['type'], to: string | null) => {
		const cancel = vi.fn();
		const at = (path: string) => ({ url: new URL(path, location.origin) });
		navigation.guard!({ type, from: at(HERE), to: to === null ? null : at(to), cancel });
		return cancel;
	};
	const dialog = () => page.getByRole('dialog', { name: 'Sair sem salvar?' });

	it('sem mudanças, não pergunta', async () => {
		await show();
		expect(go('link', '/t/lume')).not.toHaveBeenCalled();
		expect(go('leave', null)).not.toHaveBeenCalled();
	});

	it('pergunta, diz que nada se perde, e deixa sair', async () => {
		await show();
		await field('Título').fill('Meu');
		expect(go('link', '/t/lume/clientes')).toHaveBeenCalledOnce();
		await expect.element(dialog()).toMatchTextContent(/guardado só nesta aba/);
		await button('Continuar editando').click();
		await expect.element(dialog()).not.toBeInTheDocument();
		expect(navigation.goto).not.toHaveBeenCalled();
		go('popstate', '/t/lume/clientes');
		await button('Sair sem salvar').click();
		expect(navigation.goto.mock.calls[0][0]).toHaveProperty('pathname', '/t/lume/clientes');
	});

	it('fechar a aba pergunta pelo navegador', async () => {
		await show();
		await field('Título').fill('Meu');
		expect(go('leave', null)).toHaveBeenCalledOnce();
	});

	it.each([
		['link', SIGN_IN],
		['link', `${HERE}?pagina=2`],
		['goto', '/t/lume/orcamentos?excluido=1']
	] as const)('%s para %s não pergunta', async (type, to) => {
		await show();
		await field('Título').fill('Meu');
		expect(go(type, to)).not.toHaveBeenCalled();
	});
});
