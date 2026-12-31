import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { newBudgetSchema, type NewBudgetData } from '#lib/schemas/budget.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { answerApi, refusalOf } from '../../../test/api.js';
import StartForm from './StartForm.svelte';

const ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';
const nobody = { items: [], page: 1, page_size: 25, total: 0 };

const show = (customer?: { id: string; name: string }, canAddCustomer = true) => {
	const data = defaults<NewBudgetData, FormMessage>(zod4(newBudgetSchema));
	data.data.customer_id = customer?.id ?? '';
	return render(StartForm, {
		data,
		slug: 'lume',
		customer,
		canAddCustomer,
		cancelHref: '/t/lume/orcamentos',
		customersHref: '/t/lume/clientes'
	});
};
const picker = () => page.getByRole('combobox', { name: 'Cliente' });
const title = () => page.getByRole('textbox', { name: 'Título' });
const chosen = (container: Element) =>
	container.querySelector<HTMLInputElement>('input[name="customer_id"]')!.value;

afterEach(() => vi.restoreAllMocks());

describe('StartForm', () => {
	it('escolhe um cliente da busca', async () => {
		answerApi(() => ({
			...nobody,
			items: [{ id: ID, name: 'Ótica Central', document: null, email: null, phone: null }],
			total: 1
		}));
		const { container } = await show();
		await picker().click();
		await page.getByRole('option', { name: 'Ótica Central' }).click();
		await expect.element(picker()).toHaveValue('Ótica Central');
		expect(chosen(container)).toBe(ID);
	});

	it('vinda de um cliente, ele já está escolhido', async () => {
		const { container } = await show({ id: ID, name: 'Ótica Central' });
		await expect.element(picker()).toHaveValue('Ótica Central');
		expect(chosen(container)).toBe(ID);
	});

	it.each([
		['Pessoa', 'person'],
		['Empresa', 'company']
	])('cadastra ali mesmo quem ainda não existe, como %s', async (label, kind) => {
		const requests = answerApi(({ method }) =>
			method === 'POST' ? Response.json({ id: ID, name: 'Ana Lima' }, { status: 201 }) : nobody
		);
		const { container } = await show();
		await picker().fill('Ana Lima');
		await page.getByRole('option', { name: 'Cadastrar Ana Lima' }).click();
		const panel = page.getByRole('group', { name: 'Cadastrar Ana Lima como' });
		await panel.getByRole('button', { name: label }).click();
		await expect.element(picker()).toHaveValue('Ana Lima');
		expect(chosen(container)).toBe(ID);
		await expect.element(panel).not.toBeInTheDocument();
		// O próximo passo é o título.
		await expect.element(title()).toHaveFocus();
		expect(requests.filter(({ method }) => method === 'POST')).toEqual([
			{
				method: 'POST',
				url: '/api/v1/t/lume/customers',
				body: {
					kind,
					name: 'Ana Lima',
					document: null,
					email: null,
					phone: null,
					address: null,
					notes: null
				}
			}
		]);
	});

	it('clique duplo cadastra uma vez só', async () => {
		const { promise, resolve: finish } = Promise.withResolvers<Response>();
		const requests = answerApi(({ method }) => (method === 'POST' ? promise : nobody));
		await show();
		await picker().fill('Ana');
		await page.getByRole('option', { name: 'Cadastrar Ana' }).click();
		await page.getByRole('button', { name: 'Pessoa' }).dblClick();
		finish(Response.json({ id: ID, name: 'Ana' }, { status: 201 }));
		await expect.element(picker()).toHaveValue('Ana');
		expect(requests.filter(({ method }) => method === 'POST')).toHaveLength(1);
	});

	it('se o cadastro falha, diz por quê e deixa tentar de novo', async () => {
		answerApi(({ method }) => (method === 'POST' ? refusalOf(409, 'customer-limit') : nobody));
		await show();
		await picker().fill('Ana');
		await page.getByRole('option', { name: 'Cadastrar Ana' }).click();
		await page.getByRole('button', { name: 'Pessoa' }).click();
		await expect.element(page.getByRole('alert')).toMatchTextContent(/já tem 10\.000 clientes/);
		await expect.element(page.getByRole('button', { name: 'Pessoa' })).toBeEnabled();
	});

	it('no limite do plano, diz por quê, e o que foi digitado continua', async () => {
		const limit = { resource: 'customers', plan: 'Grátis', max: 50, used: 50, largest: false };
		answerApi(({ method }) =>
			method === 'POST'
				? Response.json({ type: 'plan-limit', title: '', status: 409, limit }, { status: 409 })
				: nobody
		);
		await show();
		await title().fill('Reforma');
		await picker().fill('Ana');
		await page.getByRole('option', { name: 'Cadastrar Ana' }).click();
		await page.getByRole('button', { name: 'Pessoa' }).click();
		await expect
			.element(page.getByRole('alert'))
			.toMatchTextContent(/^O plano Grátis vai até 50 clientes ativos, e a empresa já tem 50\./);
		await expect.element(title()).toHaveValue('Reforma');
		await expect.element(page.getByText('Cadastrar Ana como')).toBeVisible();
	});

	it('quem não pode cadastrar clientes não vê a oferta', async () => {
		answerApi(() => nobody);
		await show(undefined, false);
		await picker().fill('Ana');
		await expect
			.element(page.getByRole('listbox').getByText('Nenhum cliente ativo encontrado'))
			.toBeVisible();
		expect(page.getByRole('option').query()).toBeNull();
	});

	it('sem cliente nem título, mostra os dois erros e não envia', async () => {
		const requests = answerApi(() => nobody);
		await show();
		await page.getByRole('button', { name: 'Continuar' }).click();
		await expect.element(picker()).toHaveAccessibleDescription('Escolha um cliente.');
		await expect.element(title()).toHaveAccessibleDescription(/Informe o título\./);
		expect(requests).toEqual([]);
	});

	it('cabe em 375 px com um nome de 120 letras', async () => {
		answerApi(() => nobody);
		await page.viewport(375, 800);
		const { container } = await show();
		const long = 'W'.repeat(120);
		await picker().fill(long);
		await page.getByRole('option', { name: `Cadastrar ${long}` }).click();
		await expect.element(page.getByRole('button', { name: 'Pessoa' })).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
