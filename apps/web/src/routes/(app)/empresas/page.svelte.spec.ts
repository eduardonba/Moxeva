import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Page from './+page.svelte';

const TENANTS = [
	{ slug: 'atelie-lume', name: 'Ateliê Lume', role: 'owner' as const },
	{ slug: 'oficina-beta', name: 'Oficina Beta', role: 'viewer' as const }
];
const me = {
	id: '01a29fd5-236a-75ed-9575-d0b687496ed2',
	name: 'Ana',
	email: 'ana@exemplo.com',
	last_tenant: null
};

const renderPage = (tenants = TENANTS) =>
	render(Page, { data: { me: { ...me, tenants } }, params: {}, form: undefined });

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
});
