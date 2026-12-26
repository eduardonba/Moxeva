import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { toCatalogForm, type CatalogItem } from '#lib/features/catalog/item.js';
import { catalogSchema, type CatalogData } from '#lib/schemas/catalog.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import { tenantData } from '../../../../../../test/page-data.js';
import Page from './+page.svelte';

const ID = '01a29fd5-236a-75ed-9575-d0b687496ed2';
const item: CatalogItem = {
	id: ID,
	kind: 'service',
	code: null,
	name: 'Conserto',
	description: 'Troca de lente\ne ajuste',
	unit: 'hora',
	unit_price: '1234.50',
	revision: 1,
	archived: false,
	in_use: false,
	created_at: '2026-12-24T12:00:00Z',
	updated_at: '2026-12-24T12:00:00Z'
};

const dataFor = (canWrite: boolean, changes: Partial<CatalogItem> = {}) => {
	const shown = { ...item, ...changes };
	const form = defaults<CatalogData, FormMessage>(zod4(catalogSchema));
	form.data = toCatalogForm(shown);
	return {
		...tenantData(canWrite ? ['catalog.write'] : []),
		item: shown,
		form: canWrite ? form : undefined
	};
};
const show = (canWrite = true, changes: Partial<CatalogItem> = {}, result: object | null = null) =>
	render(Page, {
		data: dataFor(canWrite, changes),
		params: { slug: 'atelie-lume', id: ID },
		form: result as never
	});
const button = (name: string) => page.getByRole('button', { name, exact: true });

describe('/t/[slug]/catalogo/[id]', () => {
	it('quem pode mudar edita ali mesmo, e lê que orçamentos feitos não mudam', async () => {
		await show();
		await expect.element(page.getByRole('textbox', { name: 'Nome' })).toHaveValue('Conserto');
		await expect.element(page.getByRole('textbox', { name: 'Preço' })).toHaveValue('1.234,50');
		await expect
			.element(page.getByRole('textbox', { name: 'Preço' }))
			.toHaveAccessibleDescription('Mudar o preço não altera orçamentos já feitos.');
		for (const name of ['Salvar', 'Arquivar', 'Excluir']) {
			await expect.element(button(name)).toBeVisible();
		}
	});

	it('em um orçamento, explica por que não dá para excluir', async () => {
		await show(true, { in_use: true });
		await expect
			.element(page.getByText('Já está em um orçamento, então só pode ser arquivado.'))
			.toBeVisible();
		await expect.element(button('Arquivar')).toBeVisible();
		expect(button('Excluir').query()).toBeNull();
	});

	it('quem só lê vê os dados, sem nenhuma ação', async () => {
		const { container } = await show(false);
		const labels = [...container.querySelectorAll('dt')].map((term) => term.textContent.trim());
		expect(labels).toEqual(['Tipo', 'Unidade', 'Preço', 'Descrição']);
		await expect.element(page.getByText(/R\$\s1\.234,50/)).toBeVisible();
		expect(container.querySelector('form, button, input')).toBeNull();
	});

	it('arquivado: diz isso e oferece desarquivar', async () => {
		await show(true, { archived: true });
		await expect.element(page.getByText('Arquivado', { exact: true })).toBeVisible();
		await expect.element(button('Desarquivar')).toBeVisible();
		expect(button('Arquivar').query()).toBeNull();
	});

	it('excluir sem ter confirmado: a página pergunta', async () => {
		await show(true, {}, { place: 'item', confirming: true });
		const question = page.getByRole('alert');
		await expect.element(question).toMatchTextContent(/Excluir Conserto\?/);
		await expect.element(question.getByRole('button', { name: 'Excluir item' })).toBeVisible();
		await expect
			.element(question.getByRole('link', { name: 'Cancelar' }))
			.toHaveAttribute('href', `/t/atelie-lume/catalogo/${ID}`);
	});

	// Arquivar carrega a página de novo.
	it('arquivar não apaga o que está sendo digitado', async () => {
		const { rerender } = await show();
		await page.getByRole('textbox', { name: 'Nome' }).fill('Conserto rápido');
		await rerender({ data: dataFor(true, { archived: true }) });
		await expect.element(button('Desarquivar')).toBeVisible();
		await expect
			.element(page.getByRole('textbox', { name: 'Nome' }))
			.toHaveValue('Conserto rápido');
	});
});
