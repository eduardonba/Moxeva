import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import { PROPOSAL_STATUSES, PROPOSAL_STATUS_LABEL } from '#lib/features/proposals/status.js';
import { StatusPill } from './index.js';

describe('StatusPill', () => {
	it('rótulos em português na ordem do fluxo', () => {
		expect(PROPOSAL_STATUSES.map((s) => PROPOSAL_STATUS_LABEL[s])).toEqual([
			'Rascunho',
			'Enviada',
			'Visualizada',
			'Aprovada',
			'Recusada',
			'Vencida',
			'Cancelada'
		]);
	});

	it.each(PROPOSAL_STATUSES)('%s mostra o rótulo e esconde o ponto', async (status) => {
		const { container } = await render(StatusPill, { status });
		await expect
			.element(page.getByText(PROPOSAL_STATUS_LABEL[status], { exact: true }))
			.toBeVisible();
		const dot = container.querySelector(`.bg-status-${status}`);
		expect(dot?.getAttribute('aria-hidden')).toBe('true');
	});
});
