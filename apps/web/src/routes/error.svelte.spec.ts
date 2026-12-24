import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import ErrorPage from './+error.svelte';

const state = vi.hoisted(() => ({
	page: { status: 0, url: new URL('https://app.exemplo/t/atelie-lume/configuracoes') }
}));
vi.mock('$app/state', () => state);

function renderError(status: number) {
	state.page.status = status;
	return render(ErrorPage);
}

const retry = () => page.getByRole('link', { name: 'Tentar de novo' });

describe('página de erro', () => {
	it.each([
		[403, 'Você não tem acesso a esta página'],
		[404, 'Página não encontrada']
	])('%i diz o motivo e não oferece tentar de novo, que daria no mesmo', async (status, title) => {
		await renderError(status);
		await expect.element(page.getByRole('heading', { level: 1 })).toHaveTextContent(title);
		await expect
			.element(page.getByRole('link', { name: 'Ir para a página inicial' }))
			.toHaveAttribute('href', '/');
		await expect.element(retry()).not.toBeInTheDocument();
	});

	it('503 oferece tentar o mesmo endereço de novo', async () => {
		await renderError(503);
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Serviço indisponível no momento');
		await expect.element(retry()).toHaveAttribute('href', '/t/atelie-lume/configuracoes');
	});
});
