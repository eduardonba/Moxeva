import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import SessionList from './SessionList.svelte';

const NOW = Date.parse('2026-12-22T12:00:00Z');
const CHROME =
	'Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/147.0 Safari/537.36';

const session = (id: string, current: boolean, user_agent: string | null = CHROME) => ({
	id,
	current,
	user_agent,
	ip: '203.0.113.9',
	created_at: '2026-12-20T12:00:00Z',
	last_seen_at: current ? '2026-12-22T12:00:00Z' : '2026-12-21T11:00:00Z'
});

describe('SessionList', () => {
	it('marca o dispositivo atual, que não pode ser desconectado aqui', async () => {
		await render(SessionList, { sessions: [session('a', true)], now: NOW });
		await expect.element(page.getByText('Este dispositivo', { exact: true })).toBeVisible();
		await expect.element(page.getByText('Em uso agora · 203.0.113.9')).toBeVisible();
		await expect.element(page.getByRole('button')).not.toBeInTheDocument();
	});

	it('cada outro dispositivo tem um botão com o nome dele', async () => {
		await render(SessionList, {
			sessions: [session('a', true), session('b', false), session('c', false, null)],
			now: NOW
		});
		await expect.element(page.getByText('Último uso ontem · 203.0.113.9').first()).toBeVisible();
		await expect
			.element(page.getByRole('button', { name: 'Desconectar Chrome no Windows' }))
			.toBeVisible();
		await expect
			.element(page.getByRole('button', { name: 'Desconectar Navegador desconhecido' }))
			.toBeVisible();
	});

	it('desconectar os outros pede confirmação antes', async () => {
		await render(SessionList, { sessions: [session('a', true), session('b', false)], now: NOW });
		await page.getByRole('button', { name: 'Desconectar os outros' }).click();
		const dialog = page.getByRole('dialog', { name: 'Desconectar os outros dispositivos?' });
		await expect.element(dialog).toBeVisible();
		await page.getByRole('button', { name: 'Cancelar' }).click();
		await expect.element(dialog).not.toBeInTheDocument();
	});
});
