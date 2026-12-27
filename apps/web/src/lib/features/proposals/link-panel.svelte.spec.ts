import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import LinkPanel from './LinkPanel.svelte';

const URL_ = 'https://app.exemplo/p/segredo';
const show = (link: { url?: string; message?: string } = { url: URL_ }) =>
	render(LinkPanel, { link, onresult: vi.fn() });
const copy = () => page.getByRole('button', { name: /^(Copiar link|Copiado)$/ });
const field = () => page.getByRole('textbox', { name: 'Link da proposta' });

afterEach(() => vi.restoreAllMocks());

describe('LinkPanel', () => {
	it('copiar confirma no botão e ao leitor de tela', async () => {
		const write = vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue();
		await show();
		await copy().click();
		expect(write).toHaveBeenCalledExactlyOnceWith(URL_);
		await expect.element(copy()).toHaveTextContent('Copiado');
		await expect.element(page.getByRole('status')).toHaveTextContent('Link copiado.');
	});

	it('sem permissão de copiar, seleciona o endereço e diz o que fazer', async () => {
		vi.spyOn(navigator.clipboard, 'writeText').mockRejectedValue(new DOMException('não'));
		await show();
		await copy().click();
		await expect
			.element(page.getByRole('status'))
			.toHaveTextContent('Não deu para copiar. O link está selecionado: copie-o você.');
		const input = field().element() as HTMLInputElement;
		expect(document.activeElement).toBe(input);
		expect([input.selectionStart, input.selectionEnd]).toEqual([0, URL_.length]);
	});

	it('sem poder copiar o link, diz por quê e deixa trocar', async () => {
		await show({ message: 'Troque o link para ter um novo.' });
		await expect.element(page.getByText('Troque o link para ter um novo.')).toBeVisible();
		expect(field().query()).toBeNull();
		await expect.element(page.getByRole('button', { name: 'Trocar link' })).toBeEnabled();
	});
});
