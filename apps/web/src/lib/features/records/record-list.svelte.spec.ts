import House from 'phosphor-svelte/lib/House';
import { createRawSnippet } from 'svelte';
import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import RecordList from './RecordList.svelte';

const NO_FILTER = { q: '', kind: undefined, archived: false };

const show = (total: number, query: object = {}, at = 1) =>
	render(RecordList<string>, {
		records: { items: total ? ['Ana'] : [], page: at, page_size: 25, total },
		query: { ...NO_FILTER, ...query },
		address: '/t/lume/clientes',
		noun: { one: 'cliente', many: 'clientes' },
		empty: { icon: House, title: 'Nenhum cliente ainda', description: 'Cadastre o primeiro.' },
		children: createRawSnippet((items: () => string[]) => ({
			render: () => `<p>linhas: ${items().join()}</p>`
		}))
	});

describe('RecordList', () => {
	it('mostra os cadastros e quantos são', async () => {
		await show(1);
		await expect.element(page.getByRole('status')).toHaveTextContent('1 cliente');
		await expect.element(page.getByText('linhas: Ana')).toBeVisible();
		expect(page.getByRole('navigation').query()).toBeNull();
	});

	it('as páginas mantêm a busca e os filtros', async () => {
		await show(1234, { q: 'ana', archived: true }, 2);
		await expect.element(page.getByRole('status')).toHaveTextContent('1.234 clientes');
		await expect
			.element(page.getByRole('link', { name: /Próxima/ }))
			.toHaveAttribute('href', '/t/lume/clientes?busca=ana&arquivados=1&pagina=3');
	});

	it('sem nenhum cadastro, convida a criar o primeiro', async () => {
		await show(0);
		await expect.element(page.getByText('Nenhum cliente ainda')).toBeVisible();
		expect(page.getByRole('link').query()).toBeNull();
	});

	it('situação sem resultado também oferece limpar', async () => {
		await show(0, { state: 'open' });
		await expect.element(page.getByText('Nada corresponde aos filtros escolhidos.')).toBeVisible();
	});

	it('busca sem resultado: diz o que foi buscado e oferece limpar', async () => {
		await show(0, { q: 'zé & cia' });
		await expect.element(page.getByText('Nada corresponde a “zé & cia”.')).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Limpar a busca' }))
			.toHaveAttribute('href', '/t/lume/clientes');
	});

	it('filtro sem resultado não parece uma lista vazia', async () => {
		await show(0, { archived: true });
		await expect.element(page.getByText(/Nada corresponde aos filtros/)).toBeVisible();
	});

	it('uma busca de 120 letras cabe em 375 px', async () => {
		await page.viewport(375, 800);
		const { container } = await show(0, { q: 'W'.repeat(120) });
		await expect.element(page.getByText('Nenhum resultado')).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
