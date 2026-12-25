import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { catalogSchema, type CatalogData } from '#lib/schemas/catalog.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import CatalogForm from './CatalogForm.svelte';

const show = (values: Partial<CatalogData> = {}, message?: FormMessage) => {
	const data = defaults<CatalogData, FormMessage>(zod4(catalogSchema));
	Object.assign(data.data, values);
	data.message = message;
	return render(CatalogForm, {
		data,
		submitLabel: 'Salvar',
		itemHref: (id: string) => `/t/lume/catalogo/${id}`
	});
};
/** O rótulo de um campo obrigatório também tem o asterisco; o nome acessível, não. */
const field = (name: string) =>
	page.getByRole(name === 'Unidade' ? 'combobox' : 'textbox', { name });
const save = () => page.getByRole('button', { name: 'Salvar' }).click();

afterEach(() => vi.restoreAllMocks());

describe('CatalogForm', () => {
	it('sugere unidades, sem impedir outra', async () => {
		const { container } = await show();
		const list = field('Unidade').element().getAttribute('list')!;
		const options = container.querySelectorAll<HTMLOptionElement>(`[id="${list}"] option`);
		expect([...options].map(({ value }) => value)).toEqual([
			'un',
			'hora',
			'dia',
			'mês',
			'm²',
			'kg'
		]);
	});

	it('preço inválido não apaga o resto nem é enviado', async () => {
		const send = vi.spyOn(window, 'fetch');
		await show({ name: 'Armação', unit: 'un' });
		await field('Preço').fill('dez');
		await save();
		await expect.element(page.getByText('Digite um valor como 1.234,56.')).toBeVisible();
		await expect.element(field('Preço')).toHaveValue('dez');
		await expect.element(field('Nome')).toHaveValue('Armação');
		expect(send).not.toHaveBeenCalled();
	});

	it('envia todos os campos, com o preço exato', async () => {
		const send = vi.spyOn(window, 'fetch').mockReturnValue(new Promise(() => undefined));
		await show({ name: 'Armação', unit: 'un', revision: 4 });
		await field('Preço').fill('1.234,5');
		await save();
		await expect.poll(() => send.mock.calls.length).toBe(1);
		const sent = send.mock.calls[0][1]!.body as FormData | URLSearchParams;
		const names = [...sent.keys()].filter((name) => !name.startsWith('__'));
		expect(names.sort()).toEqual(Object.keys(catalogSchema.shape).sort());
		expect([sent.get('unit_price'), sent.get('revision')]).toEqual(['1234.50', '4']);
	});

	it('código repetido leva ao outro item', async () => {
		const existing = { id: '01a29fd5-236a-75ed-9575-d0b687496ed2', archived: false };
		await show({ name: 'Armação' }, { kind: 'duplicate', existing });
		await expect
			.element(page.getByRole('link', { name: 'Abrir o cadastro que já existe' }))
			.toHaveAttribute('href', `/t/lume/catalogo/${existing.id}`);
	});
});
