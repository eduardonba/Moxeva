import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import ListFilters from './ListFilters.svelte';

const props = {
	address: '/t/lume/clientes',
	label: 'Buscar clientes',
	placeholder: 'Nome, documento, e-mail ou telefone',
	kinds: [
		{ value: 'person', label: 'Pessoas' },
		{ value: 'company', label: 'Empresas' }
	],
	query: { q: '', kind: undefined as string | undefined, archived: false }
};

const search = () => page.getByRole('searchbox', { name: 'Buscar clientes' });
const kind = () => page.getByRole('combobox', { name: 'Tipo' });
const status = () => page.getByRole('combobox', { name: 'Situação' });
const clear = () => page.getByRole('link', { name: 'Limpar' });

/** Captura o envio e devolve os campos, sem sair da página de teste. */
function capture(container: Element) {
	const sent = vi.fn<(fields: Record<string, unknown>) => void>();
	container.addEventListener('submit', (event) => {
		event.preventDefault();
		sent(Object.fromEntries(new FormData(event.target as HTMLFormElement)));
	});
	return sent;
}

describe('ListFilters', () => {
	it('é um formulário comum, que funciona sem JavaScript e volta para a primeira página', async () => {
		const { container } = await render(ListFilters, {
			...props,
			query: { q: 'ana', kind: 'company', archived: true }
		});
		const form = container.querySelector('form')!;
		expect(form.method).toBe('get');
		expect(form.getAttribute('action')).toBe('/t/lume/clientes');
		expect(Object.fromEntries(new FormData(form))).toEqual({
			busca: 'ana',
			tipo: 'company',
			arquivados: '1'
		});
		await expect.element(page.getByRole('button', { name: 'Buscar' })).toBeVisible();
	});

	it('mudar um filtro aplica na hora, com o que já foi digitado', async () => {
		const { container } = await render(ListFilters, props);
		const sent = capture(container);
		await search().fill('ana');
		expect(sent).not.toHaveBeenCalled();
		await kind().selectOptions('Empresas');
		expect(sent).toHaveBeenLastCalledWith({ busca: 'ana', tipo: 'company', arquivados: '' });
		await status().selectOptions('Arquivados');
		expect(sent).toHaveBeenLastCalledWith({ busca: 'ana', tipo: 'company', arquivados: '1' });
	});

	it('Limpar só aparece quando há o que limpar', async () => {
		const { rerender } = await render(ListFilters, props);
		await expect.element(search()).toBeVisible();
		expect(clear().query()).toBeNull();
		for (const applied of [{ q: 'ana' }, { kind: 'person' }, { archived: true }]) {
			await rerender({ ...props, query: { ...props.query, ...applied } });
			await expect.element(clear()).toHaveAttribute('href', '/t/lume/clientes');
		}
	});

	it('limpar também esvazia o campo', async () => {
		const { rerender } = await render(ListFilters, {
			...props,
			query: { ...props.query, q: 'ana', kind: 'person' }
		});
		await rerender(props);
		await expect.element(search()).toHaveValue('');
		await expect.element(kind()).toHaveValue('');
	});

	it('sem tipos, não mostra o campo; filtrada por cliente, a busca continua dentro dele', async () => {
		const customer = '01a29fd5-236a-75ed-9575-d0b687496ed2';
		const { container } = await render(ListFilters, {
			...props,
			kinds: undefined,
			query: { q: 'reforma', kind: undefined, archived: false, customer }
		});
		await expect.element(search()).toBeVisible();
		expect(kind().query()).toBeNull();
		expect(Object.fromEntries(new FormData(container.querySelector('form')!))).toEqual({
			busca: 'reforma',
			arquivados: '',
			cliente: customer
		});
	});

	it('com situações, mudar uma aplica na hora e volta à primeira página', async () => {
		const states = [
			{ value: 'open', label: 'Aguardando resposta' },
			{ value: 'draft', label: 'Rascunho' }
		];
		const { container, rerender } = await render(ListFilters, {
			...props,
			kinds: undefined,
			states,
			query: { ...props.query, state: 'open' }
		});
		const sent = capture(container);
		await expect.element(status()).toHaveValue('open');
		await expect.element(clear()).toHaveAttribute('href', '/t/lume/clientes');
		await status().selectOptions('Rascunho');
		expect(sent).toHaveBeenLastCalledWith({ busca: '', situacao: 'draft', arquivados: '' });
		await page.getByRole('combobox', { name: 'Mostrar' }).selectOptions('Arquivados');
		expect(sent).toHaveBeenLastCalledWith({ busca: '', situacao: 'draft', arquivados: '1' });

		await rerender({ ...props, kinds: undefined, states, archivable: false });
		await expect.element(status()).toHaveValue('');
		expect(Object.fromEntries(new FormData(container.querySelector('form')!))).toEqual({
			busca: '',
			situacao: ''
		});
		expect(clear().query()).toBeNull();
	});

	it('cabe em 375 px', async () => {
		await page.viewport(375, 800);
		const { container } = await render(ListFilters, {
			...props,
			query: { ...props.query, q: 'a'.repeat(120) }
		});
		await expect.element(clear()).toBeVisible();
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});
