import { page } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import Page from './+page.svelte';

type Home = { path: string; isNew: boolean };

const renderPage = (home: Home | null) =>
	render(Page, { data: { apiStatus: 'indisponivel', home }, params: {}, form: undefined });

describe('página inicial', () => {
	it('exibe a marca, a descrição e o estado do serviço', async () => {
		await renderPage(null);
		const title = page.getByRole('heading', { level: 1 });
		await expect.element(title).toHaveTextContent('Moxeva');
		await expect.element(title.getByText('Moxeva')).toHaveClass(/text-3xl/);
		await expect.element(page.getByText('Gestão comercial', { exact: true })).toBeVisible();
		await expect.element(page.getByTestId('api-status')).toHaveTextContent('Indisponível');
	});

	it('sem sessão oferece criar conta e entrar', async () => {
		await renderPage(null);
		await expect
			.element(page.getByRole('link', { name: 'Criar conta' }))
			.toHaveAttribute('href', '/cadastro');
		await expect
			.element(page.getByRole('link', { name: 'Entrar' }))
			.toHaveAttribute('href', '/entrar');
	});

	it.each([
		['com empresa, ir para ela', { path: '/t/atelie-lume', isNew: false }, 'Ir para minha empresa'],
		[
			'sem empresa, criar a primeira',
			{ path: '/empresas/nova', isNew: true },
			'Criar minha empresa'
		]
	])('com sessão oferece só um caminho: %s', async (_, home, name) => {
		await renderPage(home);
		await expect.element(page.getByRole('link', { name })).toHaveAttribute('href', home.path);
		await expect.element(page.getByRole('link', { name: 'Entrar' })).not.toBeInTheDocument();
		await expect.element(page.getByRole('link', { name: 'Criar conta' })).not.toBeInTheDocument();
	});
});
