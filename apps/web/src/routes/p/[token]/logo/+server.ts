import { apiFor } from '#lib/server/api/client.js';
import { deliver } from '#lib/server/api/file.js';
import type { RequestHandler } from './$types';

/** O token vai no corpo, e nunca no endereço da API. */
export const GET: RequestHandler = async (event) =>
	deliver(
		event,
		await apiFor(event).POST('/v1/public/proposals/logo', {
			body: { token: event.params.token },
			parseAs: 'stream'
		})
	);
