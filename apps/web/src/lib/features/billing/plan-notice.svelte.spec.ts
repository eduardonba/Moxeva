import { expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import PlanNotice from './PlanNotice.svelte';

it('diz quanto falta e leva à página do plano', async () => {
	await render(PlanNotice, { text: 'Restam 4 clientes no plano Grátis.', slug: 'lume' });
	await expect
		.element(page.getByRole('note'))
		.toMatchTextContent(/^Restam 4 clientes no plano Grátis\. Ver plano e uso$/);
	await expect
		.element(page.getByRole('link', { name: 'Ver plano e uso' }))
		.toHaveAttribute('href', '/t/lume/configuracoes/plano');
});

it('longe do limite, não ocupa a tela', async () => {
	const { container } = await render(PlanNotice, { text: undefined, slug: 'lume' });
	expect(container.textContent.trim()).toBe('');
});
