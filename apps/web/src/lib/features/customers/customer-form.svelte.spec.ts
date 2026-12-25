import { defaults } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { customerSchema, type CustomerData } from '#lib/schemas/customer.js';
import type { FormMessage } from '#lib/utils/api-form.js';
import CustomerForm from './CustomerForm.svelte';

const show = (values: Partial<CustomerData> = {}, message?: FormMessage) => {
	const data = defaults<CustomerData, FormMessage>(zod4(customerSchema));
	Object.assign(data.data, values);
	data.message = message;
	return render(CustomerForm, {
		data,
		submitLabel: 'Salvar',
		cancelHref: '/t/lume/clientes',
		customerHref: (id: string) => `/t/lume/clientes/${id}`
	});
};
const field = (name: string) => page.getByRole('textbox', { name });

afterEach(() => vi.restoreAllMocks());

describe('CustomerForm', () => {
	it('o rótulo do documento acompanha o tipo', async () => {
		await show();
		await expect.element(field('CPF')).toBeVisible();
		await page.getByRole('combobox', { name: 'Tipo' }).selectOptions('Empresa');
		await expect.element(field('CNPJ')).toBeVisible();
	});

	it('diz que as observações são internas, e não sugere os dados de quem cadastra', async () => {
		const { container } = await show();
		await expect.element(field('Observações')).toHaveAccessibleDescription('Só a sua equipe vê.');
		expect(container.querySelector('form')!.getAttribute('autocomplete')).toBe('off');
	});

	it('documento do tipo errado é avisado antes de enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await show({ name: 'Ótica', document: '11.222.333/0001-81' });
		await page.getByRole('button', { name: 'Salvar' }).click();
		await expect
			.element(page.getByText('Este é um CNPJ. Para usá-lo, escolha Empresa.'))
			.toBeVisible();
		expect(send).not.toHaveBeenCalled();
		// Quem faz o que o aviso pede precisa ver que deu certo.
		await page.getByRole('combobox', { name: 'Tipo' }).selectOptions('Empresa');
		await expect.element(page.getByText(/Este é um CNPJ/)).not.toBeInTheDocument();
		await expect.element(field('CNPJ')).not.toHaveAttribute('aria-invalid', 'true');
	});

	it('envia todos os campos e a revisão', async () => {
		const send = vi.spyOn(window, 'fetch').mockReturnValue(new Promise(() => undefined));
		await show({ name: 'Ana', city: 'Natal', state: 'RN', revision: 7 });
		await page.getByRole('button', { name: 'Salvar' }).click();
		await expect.poll(() => send.mock.calls.length).toBe(1);
		const sent = send.mock.calls[0][1]!.body as FormData | URLSearchParams;
		const names = [...sent.keys()].filter((name) => !name.startsWith('__'));
		expect(names.sort()).toEqual(Object.keys(customerSchema.shape).sort());
		expect([sent.get('city'), sent.get('state'), sent.get('revision')]).toEqual([
			'Natal',
			'RN',
			'7'
		]);
	});

	it('documento repetido leva ao outro cadastro', async () => {
		const existing = { id: '01a29fd5-236a-75ed-9575-d0b687496ed2', archived: true };
		await show({ name: 'Ana' }, { kind: 'duplicate', existing });
		await expect
			.element(page.getByRole('link', { name: 'Abrir o cadastro que já existe' }))
			.toHaveAttribute('href', `/t/lume/clientes/${existing.id}`);
		await expect.element(field('Nome')).toHaveValue('Ana');
	});

	it('cabe em 375 px', async () => {
		await page.viewport(375, 800);
		const { container } = await show({ name: 'W'.repeat(120) });
		await expect.element(field('Nome')).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
