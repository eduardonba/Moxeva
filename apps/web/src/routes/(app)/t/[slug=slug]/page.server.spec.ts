import { isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { dashboard } from '#lib/features/dashboard/dashboard.fixture.js';
import { problem, serverEvent, thrown } from '../../../../test/server-event.js';
import { load } from './+page.server.js';

afterEach(() => vi.unstubAllGlobals());

describe('início da empresa', () => {
	it.each([
		['', '30d'],
		['?periodo=90d', '90d'],
		['?periodo=12m', '12m'],
		// O que não existe na tela não chega à API.
		['?periodo=../x', '30d']
	])('endereço %s', async (search, period) => {
		const { event, sent } = serverEvent(search, () => Response.json(dashboard()));
		expect(await load(event)).toEqual({ period, dashboard: dashboard() });
		expect(await sent()).toEqual([['GET', `/dashboard?period=${period}`, null]]);
	});

	it('se o painel falhar, a página abre sem ele', async () => {
		const { event } = serverEvent('', () => problem(503, 'overloaded'));
		expect(await load(event)).toEqual({ period: '30d', dashboard: undefined });
	});

	it('sessão encerrada manda entrar e depois volta para o mesmo período', async () => {
		const { event } = serverEvent('?periodo=90d', () => problem(401, 'unauthenticated'));
		const cause = await thrown(load(event));
		expect(isRedirect(cause) && cause.location).toBe(
			`/entrar?${new URLSearchParams({ voltar: '/t/atelie-lume?periodo=90d' })}`
		);
	});
});
