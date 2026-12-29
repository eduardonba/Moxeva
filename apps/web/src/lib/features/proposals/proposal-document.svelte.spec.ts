import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { documentItem, proposalDocument } from './proposal.fixture.js';
import ProposalDocument from './ProposalDocument.svelte';

const sheet = () => page.getByRole('article', { name: 'Proposta 12' });
const cells = (container: Element, row = 1) =>
	[...container.querySelectorAll('[role=row]')[row].querySelectorAll('[role=cell]')].map((cell) =>
		cell.textContent.trim().replace(/\s+/g, ' ')
	);
const headers = (container: Element) =>
	[...container.querySelectorAll('[role=columnheader]')].map((cell) => cell.textContent.trim());

describe('ProposalDocument', () => {
	it('mostra de quem é, para quem é e até quando vale', async () => {
		await render(ProposalDocument, { document: proposalDocument() });
		await expect.element(sheet()).toBeVisible();
		for (const text of ['Ateliê Lume', 'Proposta 12', 'Válida até 31/01/2027', 'Ótica Central']) {
			await expect.element(page.getByText(text, { exact: true })).toBeVisible();
		}
		await expect
			.element(page.getByRole('heading', { name: 'Reforma da loja', level: 2 }))
			.toBeVisible();
		expect(page.getByText(/Versão/).query()).toBeNull();
	});

	it('folha com e sem logo', async () => {
		const logo =
			'data:image/svg+xml,' +
			encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="300" height="600"/>');
		const { container, rerender } = await render(ProposalDocument, {
			document: proposalDocument(),
			logo
		});
		const image = page.getByRole('img', { name: 'Ateliê Lume', exact: true });
		await expect.element(image).toHaveAttribute('src', logo);
		await expect.poll(() => image.element().getBoundingClientRect().height).toBe(64);
		await rerender({ document: proposalDocument(), logo: undefined });
		expect(container.querySelector('img')).toBeNull();
	});

	it('a versão só aparece a partir da segunda', async () => {
		await render(ProposalDocument, { document: proposalDocument({ version: 2 }) });
		await expect.element(page.getByText('Versão 2', { exact: true })).toBeVisible();
	});

	it('itens numa tabela, com o desconto só quando há', async () => {
		await page.viewport(1000, 800);
		const { container, rerender } = await render(ProposalDocument, {
			document: proposalDocument()
		});
		expect(headers(container)).toEqual(['Item', 'Quantidade', 'Preço', 'Total']);
		expect(cells(container)).toEqual(['Instalação', '1,5 hora', 'R$ 30,00', 'R$ 45,00']);
		expect(page.getByText(/Desconto|Subtotal/).query()).toBeNull();

		const discount = { kind: 'percent' as const, value: '10.00' };
		await rerender({
			document: proposalDocument({
				items: [documentItem({ discount, total: '40.50' }), documentItem({ name: 'Lente' })],
				subtotal: '85.50',
				discount: { kind: 'amount', value: '5.50' },
				discount_total: '5.50',
				total: '80.00'
			})
		});
		expect(headers(container)).toEqual(['Item', 'Quantidade', 'Preço', 'Desconto', 'Total']);
		expect(cells(container)).toEqual(['Instalação', '1,5 hora', 'R$ 30,00', '10%', 'R$ 40,50']);
		expect(cells(container, 2)[3]).toBe('');
		const totals = container.querySelector('dl[data-totals]')!.textContent;
		expect(totals.replace(/\s+/g, ' ').trim()).toBe(
			'Subtotal R$ 85,50 Desconto R$ 5,50 Total R$ 80,00'
		);
	});

	it('a tabela vira lista a 375 px', async () => {
		await page.viewport(375, 800);
		const { container } = await render(ProposalDocument, { document: proposalDocument() });
		const [name, , , total] = [...container.querySelectorAll<HTMLElement>('[role=cell]')];
		expect(total.offsetTop).toBeGreaterThan(name.offsetTop);
	});

	it('o texto sai como foi digitado, com as quebras e sem virar HTML', async () => {
		const typed = 'Olá <b>Maria</b>\n\nVamos começar?';
		const { container } = await render(ProposalDocument, {
			document: proposalDocument({ intro: typed, terms: typed })
		});
		expect(container.querySelector('b')).toBeNull();
		const texts = [...container.querySelectorAll<HTMLElement>('.whitespace-pre-line')];
		expect(texts.map((element) => element.textContent)).toEqual([typed, typed]);
		await expect.element(page.getByRole('heading', { name: 'Condições' })).toBeVisible();
	});

	it('os dados da empresa e do cliente aparecem quando existem', async () => {
		await render(ProposalDocument, {
			document: proposalDocument({
				company: {
					name: 'Ateliê Lume',
					legal_name: 'Lume Ltda.',
					document: 'CNPJ 12.345.678/0001-95',
					email: 'oi@lume.com',
					phone: '(11) 3333-4444',
					address: ['Rua A, 10', 'Centro, São Paulo - SP']
				},
				customer: { name: 'João', document: 'CPF ***.982.247-**' }
			})
		});
		for (const text of [
			'Lume Ltda.',
			'CNPJ 12.345.678/0001-95',
			'oi@lume.com',
			'(11) 3333-4444',
			'Rua A, 10',
			'Centro, São Paulo - SP',
			'CPF ***.982.247-**'
		]) {
			await expect.element(page.getByText(text, { exact: true })).toBeVisible();
		}
	});

	it('sem os dados da empresa, não sobram linhas vazias', async () => {
		const { container } = await render(ProposalDocument, {
			document: proposalDocument({ valid_until: null })
		});
		const empty = [...container.querySelectorAll('p, li, dd, h2, h3')].filter(
			(element) => !element.textContent.trim()
		);
		expect(empty).toEqual([]);
		expect(page.getByText(/Válida até/).query()).toBeNull();
	});

	it('200 itens, nomes de 120 letras sem espaço e o maior valor cabem em 375 px', async () => {
		await page.viewport(375, 800);
		const long = 'W'.repeat(120);
		const huge = '9999999999.99';
		const items = Array.from({ length: 200 }, () =>
			documentItem({
				name: long,
				description: long,
				unit: 'W'.repeat(12),
				quantity: '999999999.999',
				unit_price: huge,
				discount: { kind: 'amount', value: huge },
				total: huge
			})
		);
		const { container } = await render(ProposalDocument, {
			document: proposalDocument({
				title: long,
				intro: long,
				terms: long,
				items,
				subtotal: huge,
				total: huge,
				customer: { name: long, document: null },
				company: {
					name: 'W'.repeat(80),
					legal_name: long,
					document: null,
					email: `${'a'.repeat(240)}@lume.com`,
					phone: null,
					address: [long]
				}
			})
		});
		await expect.element(sheet()).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});

	it('é clara mesmo com o site escuro', async () => {
		document.documentElement.dataset.theme = 'dark';
		try {
			await render(ProposalDocument, { document: proposalDocument() });
			const { backgroundColor } = getComputedStyle(sheet().element());
			expect(backgroundColor).toMatch(/rgb\(255, 255, 255\)|oklch\(1 0/);
		} finally {
			delete document.documentElement.dataset.theme;
		}
	});
});
