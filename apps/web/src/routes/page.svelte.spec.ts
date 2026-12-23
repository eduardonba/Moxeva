import { page } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import Page from './+page.svelte';

const renderPage = (signedIn: boolean) =>
	render(Page, { data: { apiStatus: 'indisponivel', signedIn }, params: {}, form: undefined });

describe('página inicial', () => {
	it('exibe a marca, a descrição e o estado do serviço', async () => {
		await renderPage(false);
		const title = page.getByRole('heading', { level: 1 });
		await expect.element(title).toHaveTextContent('Moxeva');
		await expect.element(title.getByText('Moxeva')).toHaveClass(/text-3xl/);
		await expect.element(page.getByText('Gestão comercial', { exact: true })).toBeVisible();
		await expect.element(page.getByTestId('api-status')).toHaveTextContent('Indisponível');
	});

	it('sem sessão oferece criar conta e entrar', async () => {
		await renderPage(false);
		await expect
			.element(page.getByRole('link', { name: 'Criar conta' }))
			.toHaveAttribute('href', '/cadastro');
		await expect
			.element(page.getByRole('link', { name: 'Entrar' }))
			.toHaveAttribute('href', '/entrar');
	});

	it('com sessão oferece só ir para a conta', async () => {
		await renderPage(true);
		await expect
			.element(page.getByRole('link', { name: 'Ir para minha conta' }))
			.toHaveAttribute('href', '/conta');
		await expect.element(page.getByRole('link', { name: 'Entrar' })).not.toBeInTheDocument();
	});
});
