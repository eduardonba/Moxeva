import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { AuditPage } from '#lib/features/audit/audit.js';
import type { AuditQuery } from '#lib/features/audit/audit-query.js';
import { auditEntry, auditPage, ENTRY_ID, TARGET_ID } from '#lib/features/audit/audit.fixture.js';
import { tenantData } from '../../../../../../test/page-data.js';
import Page from './+page.svelte';

const HOME = '/t/atelie-lume/configuracoes/auditoria';

const show = (audit?: Partial<AuditPage>, query: AuditQuery = {}, dateError?: string) =>
	render(Page, {
		data: {
			...tenantData(['audit.read']),
			query,
			audit: audit && auditPage(audit),
			dateError
		},
		params: { slug: 'atelie-lume' },
		form: null
	});

const people = [
	{ id: ENTRY_ID, name: 'Ana', former: false },
	{ id: TARGET_ID, name: 'Bia', former: true }
];
const labels = (name: string) =>
	[...page.getByRole('combobox', { name }).element().querySelectorAll('option')].map(
		(option) => option.label
	);
const link = (name: string) => page.getByRole('link', { name, exact: true });

describe('/t/[slug]/configuracoes/auditoria', () => {
	it('diz o que mostra e onde ficam as respostas dos clientes', async () => {
		await show({ items: [auditEntry()] });
		expect(document.title).toBe('Ateliê Lume: auditoria — Moxeva');
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent('Auditoria');
		await expect
			.element(
				page.getByText(
					'O que foi feito na empresa no último ano. As respostas que os clientes dão pelo link ficam no histórico de cada proposta.'
				)
			)
			.toBeVisible();
		await expect.element(page.getByText('Ana criou a empresa.')).toBeVisible();
		await expect.element(page.getByText('25/12/2026, 22:30')).toBeVisible();
		await expect.element(page.getByRole('status')).toHaveTextContent('1 registro nesta página');
		await expect
			.element(link('Configurações'))
			.toHaveAttribute('href', '/t/atelie-lume/configuracoes');
	});

	it('os filtros têm rótulo, marcam quem saiu e guardam o que foi escolhido', async () => {
		await show(
			{ people },
			{ person: TARGET_ID, subject: 'team', from: '2027-01-01', to: '2027-01-31' }
		);
		expect(labels('Pessoa')).toEqual(['Todas', 'Ana', 'Bia (saiu)']);
		expect(labels('Assunto')).toEqual([
			'Todos',
			'Empresa',
			'Equipe',
			'Clientes',
			'Catálogo',
			'Orçamentos',
			'Propostas'
		]);
		await expect.element(page.getByRole('combobox', { name: 'Pessoa' })).toHaveValue(TARGET_ID);
		await expect.element(page.getByRole('combobox', { name: 'Assunto' })).toHaveValue('team');
		await expect.element(page.getByLabelText('De')).toHaveValue('2027-01-01');
		await expect.element(page.getByLabelText('Até')).toHaveValue('2027-01-31');
		await expect.element(link('Limpar')).toHaveAttribute('href', HOME);
	});

	it('sem JavaScript, um filtro novo não leva o ponto da lista', async () => {
		const { container } = await show({ people }, { before: TARGET_ID });
		const form = container.querySelector('form')!;
		expect(form.method).toBe('get');
		expect(form.getAttribute('action')).toBe(HOME);
		expect([...new FormData(form).keys()]).toEqual(['pessoa', 'assunto', 'de', 'ate']);
		expect(link('Limpar').query()).toBeNull();
	});

	it('"Mais antigas" só com o que vem depois, e com os mesmos filtros', async () => {
		const items = [auditEntry()];
		const { rerender } = await show({ items, next: ENTRY_ID }, { subject: 'team' });
		await expect
			.element(link('Mais antigas'))
			.toHaveAttribute('href', `${HOME}?assunto=team&antes=${ENTRY_ID}`);
		expect(link('Voltar às mais recentes').query()).toBeNull();
		await rerender({
			data: {
				...tenantData(['audit.read']),
				query: { subject: 'team', before: ENTRY_ID },
				audit: auditPage({ items })
			}
		});
		await expect
			.element(link('Voltar às mais recentes'))
			.toHaveAttribute('href', `${HOME}?assunto=team`);
		expect(link('Mais antigas').query()).toBeNull();
	});

	it('vazia, diz por quê', async () => {
		const { rerender } = await show({});
		await expect.element(page.getByText('Nada aconteceu ainda')).toBeVisible();
		await rerender({
			data: { ...tenantData(['audit.read']), query: { subject: 'team' }, audit: auditPage() }
		});
		await expect.element(page.getByText('Nada corresponde aos filtros escolhidos.')).toBeVisible();
	});

	it('datas trocadas: a mensagem fica no campo, e a escolha continua', async () => {
		await show(
			undefined,
			{ person: ENTRY_ID, from: '2027-01-31', to: '2027-01-01' },
			'O fim precisa ser depois do começo, ou no mesmo dia.'
		);
		await expect
			.element(page.getByLabelText('Até'))
			.toHaveAccessibleDescription('O fim precisa ser depois do começo, ou no mesmo dia.');
		await expect.element(page.getByLabelText('Até')).toHaveAttribute('aria-invalid', 'true');
		await expect.element(page.getByLabelText('De')).toHaveValue('2027-01-31');
		await expect.element(page.getByRole('combobox', { name: 'Pessoa' })).toHaveValue(ENTRY_ID);
		await expect
			.element(page.getByRole('status'))
			.toHaveTextContent('O fim precisa ser depois do começo, ou no mesmo dia.');
	});

	it('nome com marcação aparece como texto', async () => {
		const target = { kind: 'customer', id: TARGET_ID, name: '<b>x</b>' } as const;
		const { container } = await show({
			items: [auditEntry({ action: 'customer.created', target })]
		});
		expect(container.querySelector('b')).toBeNull();
		const lines = [...container.querySelectorAll('li p')].map((line) => line.textContent.trim());
		expect(lines).toEqual(['Ana cadastrou o cliente <b>x</b>.']);
		await expect
			.element(link('<b>x</b>'))
			.toHaveAttribute('href', `/t/atelie-lume/clientes/${TARGET_ID}`);
	});
});
