import type { RequestEvent } from '@sveltejs/kit';
import type { components } from '#lib/api/schema.js';
import { adminApiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';

export type AdminSession = components['schemas']['AdminSession'];

type AdminEvent = Pick<RequestEvent, 'cookies' | 'getClientAddress' | 'request' | 'url'>;

/**
 * Quem administra o Moxeva, com ou sem a senha já digitada. Para os outros, a página não existe.
 * Toda action começa por aqui: ela roda antes da carga do layout, e responder qualquer outra coisa
 * diria que o endereço existe.
 */
export async function requireAdministrator(event: AdminEvent): Promise<AdminSession> {
	const result = await adminApiFor(event).GET('/v1/admin/session');
	return result.data ?? failLoad(event, result);
}
