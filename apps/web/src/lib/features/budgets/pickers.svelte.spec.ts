import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { answerApi } from '../../../test/api.js';
import CatalogPicker from './CatalogPicker.svelte';
import CustomerPicker from './CustomerPicker.svelte';

afterEach(() => void vi.restoreAllMocks());

const pageOf = (items: unknown[], total = items.length) => ({
	items,
	page: 1,
	page_size: 25,
	total
});
const combobox = () => page.getByRole('combobox');

describe('CustomerPicker', () => {
	const ana = {
		id: '0192f0c1-0000-7000-8000-000000000001',
		kind: 'person',
		name: 'Ana Lima',
		document: '52998224725',
		email: 'ana@exemplo.com',
		phone: null,
		archived: false
	};

	it('busca na empresa certa e distingue nomes iguais pelo documento', async () => {
		const requests = answerApi(() => pageOf([ana]));
		const onselect = vi.fn();
		await render(CustomerPicker, { slug: 'lume', onselect, 'aria-label': 'Cliente' });
		await combobox().fill('ana & lima');
		await page.getByRole('option', { name: /Ana Lima/ }).click();
		expect(requests.at(-1)?.url).toBe('/api/v1/t/lume/customers?q=ana+%26+lima');
		expect(onselect).toHaveBeenCalledWith({ id: ana.id, name: 'Ana Lima' });
		await expect.element(combobox()).toHaveValue('Ana Lima');
	});

	it('mostra o CPF e, sem ele, o contato', async () => {
		answerApi(() => pageOf([ana, { ...ana, id: 'outro', document: null }]));
		await render(CustomerPicker, { slug: 'lume', onselect: vi.fn(), 'aria-label': 'Cliente' });
		await combobox().click();
		await expect.element(page.getByText('529.982.247-25')).toBeVisible();
		await expect.element(page.getByText('ana@exemplo.com')).toBeVisible();
	});

	it('sem resultado, oferece cadastrar', async () => {
		answerApi(() => pageOf([]));
		const oncreate = vi.fn();
		await render(CustomerPicker, {
			slug: 'lume',
			onselect: vi.fn(),
			oncreate,
			'aria-label': 'Cliente'
		});
		await combobox().fill('Dora Reis');
		await page.getByRole('option', { name: 'Cadastrar Dora Reis' }).click();
		expect(oncreate).toHaveBeenCalledWith('Dora Reis');
	});
});

describe('CatalogPicker', () => {
	const paint = {
		id: '0192f0c1-0000-7000-8000-000000000002',
		kind: 'service',
		code: 'PINT-1',
		name: 'Pintura',
		description: 'Duas demãos',
		unit: 'm²',
		unit_price: '1234.50',
		archived: false
	};

	it('mostra código e preço, entrega o item e se esvazia para o próximo', async () => {
		const requests = answerApi(() => pageOf([paint]));
		const onselect = vi.fn();
		await render(CatalogPicker, { slug: 'lume', onselect, 'aria-label': 'Item do catálogo' });
		await combobox().click();
		await expect.element(page.getByText(/^PINT-1 · R\$\s1\.234,50 por m²$/)).toBeVisible();
		await page.getByRole('option', { name: /Pintura/ }).click();
		expect(requests.at(-1)?.url).toBe('/api/v1/t/lume/catalog');
		expect(onselect).toHaveBeenCalledWith(paint);
		await expect.element(combobox()).toHaveValue('');
	});
});
