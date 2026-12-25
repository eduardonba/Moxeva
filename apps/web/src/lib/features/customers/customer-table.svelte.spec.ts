import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { components } from '#lib/api/schema.js';
import CustomerTable from './CustomerTable.svelte';

type Customer = components['schemas']['CustomerSummary'];

const bia: Customer = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	kind: 'person',
	name: 'Bia Souza',
	document: '52998224725',
	email: 'bia@x.com',
	phone: '(11) 98765-4321',
	archived: false
};
const show = (customers: Customer[]) =>
	render(CustomerTable, {
		customers,
		href: (id: string) => `/t/lume/clientes/${id}`
	});

describe('CustomerTable', () => {
	it('mostra nome, documento e contatos', async () => {
		await page.viewport(1280, 800);
		await show([bia]);
		await expect
			.element(page.getByRole('link', { name: 'Bia Souza' }))
			.toHaveAttribute('href', `/t/lume/clientes/${bia.id}`);
		await expect.element(page.getByRole('cell', { name: '529.982.247-25' })).toBeVisible();
		const contact = page.getByRole('cell', { name: 'bia@x.com (11) 98765-4321' });
		await expect.element(contact).toBeVisible();
	});

	it('no celular, o resto vai embaixo do nome, uma vez só', async () => {
		await page.viewport(375, 800);
		await show([bia]);
		await expect
			.element(page.getByRole('cell'))
			.toMatchTextContent(/^Bia Souza\s*529\.982\.247-25\s*bia@x\.com$/);
	});

	it('o CPF digitado também como telefone não quebra a lista', async () => {
		await page.viewport(375, 800);
		await show([{ ...bia, email: null, phone: '529.982.247-25' }]);
		await expect
			.element(page.getByRole('cell'))
			.toMatchTextContent(/^Bia Souza\s*529\.982\.247-25\s*529\.982\.247-25$/);
	});

	it('o e-mail digitado também como telefone não quebra a lista', async () => {
		await page.viewport(1280, 800);
		const email = '11987654321@x.com';
		await show([{ ...bia, email, phone: email }]);
		await expect.element(page.getByRole('cell', { name: `${email} ${email}` })).toBeVisible();
	});

	it('um nome de 120 letras sem espaço não alarga a página', async () => {
		await page.viewport(375, 800);
		const name = 'W'.repeat(120);
		const { container } = await show([{ ...bia, name, document: null, email: null, phone: null }]);
		await expect.element(page.getByRole('link')).toHaveAttribute('title', name);
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
