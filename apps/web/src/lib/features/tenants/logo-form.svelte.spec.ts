import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { CONFIRMED } from '#lib/utils/action.js';
import LogoForm from './LogoForm.svelte';

const CHANGED = '2026-12-29T12:00:00Z';
const tenant = (logo_updated_at: string | null = null) => ({
	slug: 'atelie-lume',
	name: 'Ateliê Lume',
	logo_updated_at
});
const field = () => page.getByLabelText('Escolher imagem');
const button = (name: string) => page.getByRole('button', { name, exact: true });
/** Um arquivo do tamanho e do tipo pedidos. */
const image = (size: number, type = 'image/png', name = 'logo.png') =>
	new File([new Uint8Array(size)], name, { type });
const HELP = 'PNG ou JPEG, até 1 MB. Aparece nas propostas e nos PDFs, inclusive nas já enviadas.';

afterEach(() => vi.restoreAllMocks());

/** O envio nunca responde: aqui importa o que sai. */
const watch = () =>
	vi.spyOn(window, 'fetch').mockReturnValue(new Promise<Response>(() => undefined));

describe('LogoForm', () => {
	it('sem logo: explica e deixa escolher, sem o que remover', async () => {
		await render(LogoForm, { address: '/t/atelie-lume/configuracoes', tenant: tenant() });
		await expect.element(field()).toHaveAccessibleDescription(HELP);
		await expect.element(page.getByText('Nenhuma logo ainda.')).toBeVisible();
		expect(page.getByRole('img').query()).toBeNull();
		expect(button('Remover').query()).toBeNull();
	});

	it('com logo: mostra a de agora, sobre fundo claro também no tema escuro', async () => {
		await render(LogoForm, { address: '/t/atelie-lume/configuracoes', tenant: tenant(CHANGED) });
		const current = page.getByRole('img', { name: 'Logo de Ateliê Lume' });
		await expect
			.element(current)
			.toHaveAttribute('src', '/api/v1/t/atelie-lume/logo?v=2026-12-29T12%3A00%3A00Z');
		expect(current.element().closest('[data-theme]')).toHaveAttribute('data-theme', 'light');
	});

	it.each([
		['um byte acima de 1 MB', image(1_048_577), 'A imagem passa de 1 MB. Use uma menor.'],
		['SVG', image(10, 'image/svg+xml', 'logo.svg'), 'Use uma imagem PNG ou JPEG.'],
		['nada', undefined, 'Escolha uma imagem.']
	])('recusa antes de enviar: %s', async (_, file, text) => {
		const send = watch();
		await render(LogoForm, { address: '/t/atelie-lume/configuracoes', tenant: tenant() });
		if (file) await field().upload(file);
		await button('Enviar imagem').click();
		await expect.element(field()).toHaveAccessibleDescription(`${HELP} ${text}`);
		await expect.element(field()).toHaveAttribute('aria-invalid', 'true');
		await expect.element(field()).toHaveFocus();
		expect(send).not.toHaveBeenCalled();
	});

	it('escolher outra apaga o aviso da anterior', async () => {
		await render(LogoForm, { address: '/t/atelie-lume/configuracoes', tenant: tenant() });
		await field().upload(image(1_048_577));
		// Avisa já na escolha, sem esperar o envio.
		await expect.element(field()).toHaveAttribute('aria-invalid', 'true');
		await field().upload(image(1_048_576));
		await expect.element(field()).toHaveAccessibleDescription(HELP);
	});

	it('envia a imagem uma vez, mesmo com clique duplo', async () => {
		const send = watch();
		await render(LogoForm, { address: '/t/atelie-lume/configuracoes', tenant: tenant() });
		await field().upload(image(1_048_576, 'image/jpeg', 'foto.jpg'));
		await button('Enviar imagem').dblClick();
		await vi.waitFor(() => expect(send).toHaveBeenCalled());
		expect(send).toHaveBeenCalledTimes(1);
		const [url, init] = send.mock.calls[0];
		expect(new URL(url as URL).search).toBe('?/logo');
		const sent = (init!.body as FormData).get('logo') as File;
		expect([sent.name, sent.size]).toEqual(['foto.jpg', 1_048_576]);
	});

	it('a recusa do servidor aparece no campo', async () => {
		const notice = { kind: 'error' as const, text: 'Não foi possível ler esta imagem.' };
		await render(LogoForm, { address: '/t/atelie-lume/configuracoes', tenant: tenant(), notice });
		await expect.element(field()).toHaveAccessibleDescription(`${HELP} ${notice.text}`);
	});

	it('remover pergunta antes', async () => {
		const send = watch();
		await render(LogoForm, { address: '/t/atelie-lume/configuracoes', tenant: tenant(CHANGED) });
		await button('Remover').click();
		await expect
			.element(page.getByRole('dialog', { name: 'Remover a logo?' }))
			.toHaveAccessibleDescription(
				'Ela sai de todas as propostas e dos PDFs, inclusive das já enviadas.'
			);
		expect(send).not.toHaveBeenCalled();
		await button('Remover logo').click();
		await vi.waitFor(() => expect(send).toHaveBeenCalledTimes(1));
		const [url, init] = send.mock.calls[0];
		expect(new URL(url as URL).search).toBe('?/remover-logo');
		expect(Object.fromEntries(new URLSearchParams(init!.body as URLSearchParams))).toEqual(
			CONFIRMED
		);
	});

	it('sem JavaScript, a pergunta de antes de remover vem na página', async () => {
		await render(LogoForm, {
			address: '/t/atelie-lume/configuracoes',
			tenant: tenant(CHANGED),
			confirming: true
		});
		await expect.element(page.getByText('Remover a logo?')).toBeVisible();
		await expect.element(button('Remover logo')).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Cancelar' }))
			.toHaveAttribute('href', '/t/atelie-lume/configuracoes');
	});
});
