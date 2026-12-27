import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import ArchiveActions from './ArchiveActions.svelte';

const props = {
	archived: false,
	name: 'Ótica Central',
	warning: 'Não dá para desfazer.',
	confirmLabel: 'Excluir cliente',
	onresult: vi.fn()
};
const remove = () => page.getByRole('button', { name: 'Excluir' });

describe('ArchiveActions', () => {
	it('sem impedimento, dá para excluir', async () => {
		await render(ArchiveActions, props);
		await expect.element(remove()).toBeVisible();
	});

	it('com impedimento, a razão fica no lugar do botão', async () => {
		await render(ArchiveActions, { ...props, blocked: 'Este orçamento tem proposta.' });
		await expect.element(page.getByText('Este orçamento tem proposta.')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Arquivar' })).toBeVisible();
		expect(remove().query()).toBeNull();
	});
});
