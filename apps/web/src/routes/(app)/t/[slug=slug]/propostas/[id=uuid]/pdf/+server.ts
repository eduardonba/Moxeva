import { apiFor } from '#lib/server/api/client.js';
import { deliver } from '#lib/server/api/file.js';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) =>
	deliver(
		event,
		await apiFor(event).GET('/v1/t/{slug}/proposals/{id}/pdf', {
			params: { path: event.params },
			parseAs: 'stream'
		})
	);
