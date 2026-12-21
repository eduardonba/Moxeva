import { createApiClient } from '#lib/server/api/client.js';
import type { PageServerLoad } from './$types';

export type ApiStatus = 'disponivel' | 'indisponivel';

/** Consulta a prontidão da API Rust pelo cliente tipado: prova a integração BFF → API → banco. */
export const load: PageServerLoad = async () => {
	let apiStatus: ApiStatus = 'indisponivel';
	try {
		const { response } = await createApiClient().GET('/health/ready');
		if (response.ok) apiStatus = 'disponivel';
	} catch {
		// API fora do ar ou sem resposta no tempo limite: a página continua funcionando.
	}
	return { apiStatus };
};
