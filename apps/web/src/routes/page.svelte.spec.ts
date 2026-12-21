import { page } from 'vitest/browser';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import Page from './+page.svelte';

describe('página inicial', () => {
	it('exibe o título do produto e o estado da API', async () => {
		await render(Page, { data: { apiStatus: 'indisponivel' }, params: {}, form: undefined });
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Gestão comercial');
		await expect.element(page.getByTestId('api-status')).toHaveTextContent('API: indisponível');
	});
});
