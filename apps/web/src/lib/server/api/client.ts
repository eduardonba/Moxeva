import createClient from 'openapi-fetch';
import { API_INTERNAL_URL, BFF_API_TIMEOUT_MS } from '$app/env/private';
import type { paths } from '#lib/api/schema.js';

/**
 * Cliente tipado da API para uso no servidor (load functions e form actions).
 * Os tipos vêm de `src/lib/api/schema.d.ts`, gerado do OpenAPI da API Rust:
 * rode `pnpm --filter web api:types` depois de mudar a API.
 */
export function createApiClient(fetchFn: typeof fetch = fetch) {
	return createClient<paths>({
		baseUrl: API_INTERNAL_URL,
		fetch: (request) => fetchFn(request, { signal: AbortSignal.timeout(BFF_API_TIMEOUT_MS) })
	});
}

export type ApiClient = ReturnType<typeof createApiClient>;
