import { afterEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { CONFIRMED } from '#lib/utils/action.js';
import { ConfirmForm } from './index.js';

// A action troca a parte do endereço depois do "?", e sem cuidado a página 3 viraria a 1.
vi.mock('$app/state', () => ({
	page: { url: new URL('https://app.exemplo/t/lume/membros?pagina=3') }
}));

const props = {
	action: '?/remover' as const,
	fields: { id: 'a1', origem: 'lista' },
	label: 'Remover',
	accessibleLabel: 'Remover Bia Souza',
	title: 'Remover Bia Souza?',
	description: 'Ela perde o acesso agora.',
	confirmLabel: 'Remover da empresa'
};

const opener = () => page.getByRole('button', { name: 'Remover Bia Souza' });
const dialog = () => page.getByRole('dialog', { name: 'Remover Bia Souza?' });
const confirm = () => page.getByRole('button', { name: 'Remover da empresa' });

afterEach(() => vi.restoreAllMocks());

describe('ConfirmForm', () => {
	it('o clique pergunta antes, sem enviar', async () => {
		const send = vi.spyOn(window, 'fetch');
		await render(ConfirmForm, props);
		await opener().click();
		await expect.element(dialog()).toBeVisible();
		await expect.element(dialog()).toHaveAccessibleDescription('Ela perde o acesso agora.');
		expect(send).not.toHaveBeenCalled();
	});

	it.each([
		['Cancelar', () => page.getByRole('button', { name: 'Cancelar' }).click()],
		['Esc', () => userEvent.keyboard('{Escape}')]
	])('%s fecha sem enviar e devolve o foco ao botão', async (_, close) => {
		const send = vi.spyOn(window, 'fetch');
		await render(ConfirmForm, props);
		await opener().click();
		await expect.element(dialog()).toBeVisible();
		await close();
		await expect.element(dialog()).not.toBeInTheDocument();
		await expect.element(opener()).toHaveFocus();
		expect(send).not.toHaveBeenCalled();
	});

	it('confirmar envia os campos uma vez, mesmo com clique duplo', async () => {
		const send = vi.spyOn(window, 'fetch').mockReturnValue(new Promise(() => undefined));
		await render(ConfirmForm, props);
		await opener().click();
		await confirm().dblClick();
		await expect.element(confirm()).toHaveAttribute('aria-busy', 'true');
		expect(send).toHaveBeenCalledTimes(1);
		const [url, init] = send.mock.calls[0];
		expect(new URL(url as URL).search).toBe('?/remover&pagina=3');
		const body = new URLSearchParams(init!.body as URLSearchParams);
		expect(Object.fromEntries(body)).toEqual({ id: 'a1', origem: 'lista', ...CONFIRMED });
	});

	// Fechar no meio do envio pareceria uma desistência, e a ação já foi.
	it('durante o envio não dá para cancelar nem fechar', async () => {
		vi.spyOn(window, 'fetch').mockReturnValue(new Promise(() => undefined));
		await render(ConfirmForm, props);
		await opener().click();
		await confirm().click();
		await expect.element(page.getByRole('button', { name: 'Cancelar' })).toBeDisabled();
		await expect.element(page.getByRole('button', { name: 'Fechar' })).toBeDisabled();
		await userEvent.keyboard('{Escape}');
		// No canto: o meio do fundo fica embaixo da janela.
		await userEvent.click(document.elementFromPoint(2, 2)!, { position: { x: 2, y: 2 } });
		// A janela some com uma animação curta; se fosse fechar, já teria começado.
		await new Promise((resolve) => setTimeout(resolve, 300));
		await expect.element(dialog()).toBeVisible();
	});

	it('com motivo para esperar, o botão fica desativado e diz qual é', async () => {
		await render(ConfirmForm, { ...props, blocked: 'Salve antes.' });
		await expect.element(opener()).toBeDisabled();
		await expect.element(opener()).toHaveAccessibleDescription('Salve antes.');
	});

	it('ao fechar, o foco pode ir para um lugar melhor que o botão', async () => {
		const target = document.createElement('p');
		target.tabIndex = -1;
		document.body.append(target);
		onTestFinished(() => target.remove());
		await render(ConfirmForm, { ...props, focusAfter: () => target });
		await opener().click();
		await page.getByRole('button', { name: 'Cancelar' }).click();
		await expect.poll(() => document.activeElement).toBe(target);
	});

	it('um nome de 80 letras cabe no diálogo em 375 px', async () => {
		await page.viewport(375, 800);
		const name = 'B'.repeat(80);
		await render(ConfirmForm, {
			...props,
			title: `Remover ${name}?`,
			description: `${name} perde o acesso agora.`
		});
		await opener().click();
		const box = page.getByRole('dialog').element();
		await expect.element(confirm()).toBeVisible();
		expect(box.scrollWidth).toBeLessThanOrEqual(box.clientWidth);
		expect(confirm().element().getBoundingClientRect().right).toBeLessThanOrEqual(375);
	});

	// Antes de o JavaScript carregar, o botão envia direto: os campos precisam estar nele também, e
	// a action precisa saber que ninguém confirmou.
	it('o formulário do botão leva os mesmos campos, sem a confirmação', async () => {
		await render(ConfirmForm, props);
		const form = opener().element().closest('form')!;
		expect(form.getAttribute('action')).toBe('?/remover&pagina=3');
		expect(Object.fromEntries(new FormData(form))).toEqual({ id: 'a1', origem: 'lista' });
	});
});
