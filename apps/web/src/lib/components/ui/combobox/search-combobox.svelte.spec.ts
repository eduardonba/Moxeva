import { describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import ComboboxHarness from './ComboboxHarness.test.svelte';
import type { SearchOption, SearchResult } from './index.js';

const NAMES = ['Ana Lima', 'Bia Rocha', 'Caio Dias'];
const found = (names: string[], total = names.length): SearchResult => ({
	options: names.map((name) => ({ value: name, label: name, hint: `CPF de ${name}` })),
	total
});
const input = () => page.getByRole('combobox', { name: 'Cliente' });

describe('SearchCombobox', () => {
	it('ao abrir já mostra os primeiros, e setas com Enter escolhem', async () => {
		const onselect = vi.fn<(option: SearchOption) => void>();
		await render(ComboboxHarness, { search: () => Promise.resolve(found(NAMES)), onselect });
		await input().click();
		await expect.element(page.getByRole('option', { name: /Ana Lima/ })).toBeVisible();
		await expect.element(page.getByText('CPF de Ana Lima')).toBeVisible();
		await userEvent.keyboard('{ArrowDown}{ArrowDown}{Enter}');
		await expect.poll(() => onselect.mock.calls.length).toBe(1);
		expect(NAMES).toContain(onselect.mock.calls[0][0].label);
		await expect.element(input()).toHaveValue(onselect.mock.calls[0][0].label);
		await expect.element(page.getByRole('option')).not.toBeInTheDocument();
	});

	it('Enter antes de os resultados chegarem espera, sem apagar o que foi digitado', async () => {
		const search = () => new Promise<SearchResult>(() => {});
		await render(ComboboxHarness, { search });
		await input().fill('tinta');
		await userEvent.keyboard('{Enter}');
		await expect.element(input()).toHaveValue('tinta');
		await expect.element(page.getByRole('status')).toHaveTextContent('Buscando…');
	});

	it('Enter logo depois de digitar não escolhe um resultado do texto antigo', async () => {
		const onselect = vi.fn();
		const search = (text: string) =>
			text ? new Promise<SearchResult>(() => {}) : Promise.resolve(found(NAMES));
		await render(ComboboxHarness, { search, onselect });
		await input().click();
		await expect.element(page.getByRole('option', { name: /Ana Lima/ })).toBeVisible();
		await userEvent.keyboard('{ArrowDown}');
		await input().fill('bia');
		await userEvent.keyboard('{Enter}');
		await expect.element(input()).toHaveValue('bia');
		await expect.element(page.getByRole('status')).toHaveTextContent('Buscando…');
		expect(onselect).not.toHaveBeenCalled();
	});

	it('Esc fecha sem escolher', async () => {
		const onselect = vi.fn();
		await render(ComboboxHarness, { search: () => Promise.resolve(found(NAMES)), onselect });
		await input().click();
		await expect.element(page.getByRole('option', { name: /Ana Lima/ })).toBeVisible();
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('option')).not.toBeInTheDocument();
		expect(onselect).not.toHaveBeenCalled();
	});

	it('digitar busca uma vez, e a resposta antiga não substitui a nova', async () => {
		const answers = new Map<string, (result: SearchResult) => void>();
		const search = vi.fn(
			(text: string) => new Promise<SearchResult>((resolve) => answers.set(text, resolve))
		);
		await render(ComboboxHarness, { search });
		await input().fill('a');
		await expect.poll(() => answers.has('a')).toBe(true);
		await input().fill('bia');
		await expect.poll(() => answers.has('bia')).toBe(true);
		answers.get('bia')!(found(['Bia Rocha']));
		await expect.element(page.getByRole('option', { name: /Bia Rocha/ })).toBeVisible();
		answers.get('a')!(found(['Ana Lima']));
		await new Promise((resolve) => setTimeout(resolve, 50));
		await expect.element(page.getByRole('option', { name: /Ana Lima/ })).not.toBeInTheDocument();
	});

	it('enquanto busca, sem resultado e com erro, diz o que acontece', async () => {
		const answers: ((result: SearchResult | null) => void)[] = [];
		const search = () => new Promise<SearchResult | null>((resolve) => answers.push(resolve));
		await render(ComboboxHarness, { search });
		await input().fill('zz');
		const status = page.getByRole('status');
		await expect.element(status).toHaveTextContent('Buscando…');
		await expect.poll(() => answers.length).toBeGreaterThan(0);
		answers.at(-1)!(found([]));
		await expect.element(status).toHaveTextContent('Nenhum cliente encontrado');

		await input().fill('zzz');
		await expect.poll(() => answers.length).toBeGreaterThan(1);
		answers.at(-1)!(null);
		await expect.element(status).toHaveTextContent('Não foi possível buscar.');
		const tries = answers.length;
		await page.getByRole('option', { name: 'Tentar de novo' }).click();
		await expect.poll(() => answers.length).toBeGreaterThan(tries);
	});

	it('com mais resultados do que cabem, pede para continuar digitando', async () => {
		await render(ComboboxHarness, { search: () => Promise.resolve(found(NAMES, 300)) });
		await input().click();
		await expect
			.element(page.getByRole('status'))
			.toHaveTextContent('Mostrando 3 de 300. Continue digitando.');
	});

	it('oferece criar o que não existe', async () => {
		const oncreate = vi.fn();
		await render(ComboboxHarness, { search: () => Promise.resolve(found([])), oncreate });
		await input().fill('  Dora  Reis ');
		await page.getByRole('option', { name: 'Cadastrar Dora Reis' }).click();
		expect(oncreate).toHaveBeenCalledWith('Dora Reis');
	});

	it('pode esvaziar depois de escolher, para adicionar outro', async () => {
		await render(ComboboxHarness, {
			search: () => Promise.resolve(found(NAMES)),
			clearOnSelect: true
		});
		await input().click();
		await page.getByRole('option', { name: /Bia Rocha/ }).click();
		await expect.element(input()).toHaveValue('');
	});

	it('sair sem escolher não deixa um texto que parece uma escolha', async () => {
		await render(ComboboxHarness, { search: () => Promise.resolve(found(NAMES)) });
		await input().click();
		await page.getByRole('option', { name: /Bia Rocha/ }).click();
		await expect.element(input()).toHaveValue('Bia Rocha');
		await input().fill('ana');
		await expect.element(page.getByRole('option', { name: /Ana Lima/ })).toBeVisible();
		await userEvent.keyboard('{Escape}');
		await expect.element(input()).toHaveValue('Bia Rocha');
	});

	it('um nome de 120 letras cabe numa tela de 375 px', async () => {
		await page.viewport(375, 700);
		await render(ComboboxHarness, { search: () => Promise.resolve(found(['W'.repeat(120)])) });
		await input().click();
		await expect.element(page.getByRole('option')).toBeVisible();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(375);
		const box = page.getByRole('option').element().getBoundingClientRect();
		expect(box.right).toBeLessThanOrEqual(375);
	});
});
