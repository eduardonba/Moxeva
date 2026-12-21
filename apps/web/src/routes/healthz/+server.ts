import type { RequestHandler } from './$types';

/**
 * Liveness do servidor SvelteKit, usado pelo HEALTHCHECK do container.
 * Não consulta a API: a prontidão da API tem health check próprio.
 */
export const GET: RequestHandler = () =>
	new Response('ok', { headers: { 'content-type': 'text/plain', 'cache-control': 'no-store' } });
