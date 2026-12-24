import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Harness from './ActionFormHarness.test.svelte';

// A action troca a parte do endereço depois do "?", e sem cuidado a página 3 viraria a 1.
vi.mock('$app/state', () => ({
	page: { url: new URL('https://app.exemplo/t/lume/membros?pagina=3') }
}));

const save = () => page.getByRole('button', { name: 'Salvar' });
const role = () => page.getByRole('combobox', { name: 'Função' });

afterEach(() => vi.restoreAllMocks());

describe('ActionForm', () => {
	it('envia os campos uma vez, mesmo com clique duplo, e mostra que está esperando', async () => {
		const send = vi.spyOn(window, 'fetch').mockReturnValue(new Promise(() => undefined));
		await render(Harness);
		await role().selectOptions('Leitura');
		await save().dblClick();
		await expect.element(save()).toHaveAttribute('aria-busy', 'true');
		expect(send).toHaveBeenCalledTimes(1);
		const [url, init] = send.mock.calls[0];
		expect(new URL(url as URL).search).toBe('?/funcao&pagina=3');
		const body = new URLSearchParams(init!.body as URLSearchParams);
		expect(Object.fromEntries(body)).toEqual({ id: 'a1', role: 'viewer' });
	});
});
