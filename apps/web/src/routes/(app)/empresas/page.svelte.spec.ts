import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Page from './+page.svelte';

const TENANTS = [
	{ slug: 'atelie-lume', name: 'Ateliê Lume', role: 'owner' as const, suspended: false },
	{ slug: 'oficina-beta', name: 'Oficina Beta', role: 'viewer' as const, suspended: false }
];
const me = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	name: 'Ana',
	email: 'ana@exemplo.com',
	last_tenant: null
};

const renderPage = (tenants = TENANTS, form: unknown = null) =>
	render(Page, { data: { me: { ...me, tenants } }, params: {}, form: form as never });

describe('/empresas', () => {
	it('cada empresa leva para dentro dela e mostra a função da pessoa', async () => {
		await renderPage();
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Suas empresas');
		const lume = page.getByRole('link', { name: /^Ateliê Lume/ });
		await expect.element(lume).toHaveAttribute('href', '/t/atelie-lume');
		await expect.element(lume.getByText('Dono')).toBeVisible();
		const beta = page.getByRole('link', { name: /^Oficina Beta/ });
		await expect.element(beta).toHaveAttribute('href', '/t/oficina-beta');
		await expect.element(beta.getByText('Leitura')).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Criar empresa' }))
			.toHaveAttribute('href', '/empresas/nova');
	});

	it('diz por escrito qual está suspensa', async () => {
		await renderPage([TENANTS[0], { ...TENANTS[1], suspended: true }]);
		await expect
			.element(page.getByRole('link', { name: /^Oficina Beta/ }).getByText('Suspensa'))
			.toBeVisible();
		expect(page.getByText('Suspensa').elements()).toHaveLength(1);
	});

	// Carregar o link já conta como abrir a empresa, e o próximo login iria para ela.
	it('passar o mouse não carrega a empresa', async () => {
		await renderPage();
		const link = page.getByRole('link', { name: /^Oficina Beta/ }).element();
		expect(link.closest('[data-sveltekit-preload-data="false"]')).not.toBeNull();
	});

	it('sem empresas explica e oferece criar a primeira, com um botão só', async () => {
		await renderPage([]);
		await expect
			.element(page.getByText('Você ainda não participa de nenhuma empresa'))
			.toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Criar empresa' }))
			.toHaveAttribute('href', '/empresas/nova');
		expect(page.getByRole('link', { name: 'Criar empresa' }).elements()).toHaveLength(1);
	});

	it('sair pergunta antes e diz como voltar', async () => {
		const { container } = await renderPage();
		await page.getByRole('button', { name: 'Sair da empresa Ateliê Lume' }).click();
		await expect
			.element(page.getByRole('dialog', { name: 'Sair de Ateliê Lume?' }))
			.toHaveAccessibleDescription(/^Você perde o acesso agora, e só volta com um novo convite\./);
		const form = container.querySelector<HTMLFormElement>('form[action="?/sair"]')!;
		expect(Object.fromEntries(new FormData(form))).toEqual({ slug: 'atelie-lume' });
	});

	it('uma recusa aparece na página', async () => {
		const text = 'Você é o único Dono. Torne outra pessoa Dono antes de sair.';
		await renderPage(TENANTS, { place: 'empresas', notice: { kind: 'error', text } });
		await expect.element(page.getByRole('alert')).toHaveTextContent(text);
	});

	it('um nome de 80 letras cabe em 375 px, com o botão de sair', async () => {
		await page.viewport(375, 800);
		await renderPage([{ ...TENANTS[0], name: 'L'.repeat(80) }]);
		// "Sair" sozinho é o que o menu da conta usa para encerrar a sessão.
		const leave = page.getByRole('button', { name: /^Sair da empresa/ });
		await expect.element(leave).toBeVisible();
		await expect.element(leave).toMatchTextContent(/^\s*Sair da empresa\s*$/);
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(375);
		const name = page.getByText('L'.repeat(80)).element();
		expect(name.getBoundingClientRect().width).toBeGreaterThan(100);
	});
});
