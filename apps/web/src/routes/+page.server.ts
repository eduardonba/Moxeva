import { createApiClient } from '#lib/server/api/client.js';
import type { PageServerLoad } from './$types';

export type ApiStatus = 'disponivel' | 'indisponivel';

/** Com a API fora do ar a página continua abrindo e diz isso no rodapé. */
export const load: PageServerLoad = async ({ locals }) => {
	const { response } = await createApiClient().GET('/health/ready');
	const apiStatus: ApiStatus = response.ok ? 'disponivel' : 'indisponivel';
	return { apiStatus, signedIn: locals.session.kind === 'active' };
};
