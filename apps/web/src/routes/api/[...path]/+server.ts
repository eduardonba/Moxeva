import { API_INTERNAL_URL, BFF_API_TIMEOUT_MS } from '$app/env/private';
import { proxyRequest } from '#lib/server/api/proxy.js';
import type { RequestHandler } from './$types';

/**
 * Único ponto de entrada do navegador para a API (BFF). Só os métodos exportados aqui são
 * aceitos; o SvelteKit responde 405 aos demais (inclusive OPTIONS: não há CORS).
 */
const handler: RequestHandler = ({ request, params, url, getClientAddress }) =>
	proxyRequest(
		{
			request,
			path: params.path,
			search: url.search,
			appOrigin: url.origin,
			clientAddress: getClientAddress()
		},
		{ baseUrl: API_INTERNAL_URL, timeoutMs: BFF_API_TIMEOUT_MS }
	);

export const GET = handler;
export const POST = handler;
export const PUT = handler;
export const PATCH = handler;
export const DELETE = handler;
