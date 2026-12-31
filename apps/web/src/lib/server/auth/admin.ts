import type { RequestEvent } from '@sveltejs/kit';
import type { components } from '#lib/api/schema.js';
import { adminApiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import { readAdminToken, readSessionToken } from './cookie.js';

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

/**
 * Se `/admin` existe para quem pede. Sem resposta da API, só para quem já digitou a senha nela: o
 * erro ajuda essa pessoa, e contaria às outras que a administração existe.
 */
export async function mayOpenAdmin(event: AdminEvent): Promise<boolean> {
	if (!readSessionToken(event.cookies)) return false;
	const { data, response } = await adminApiFor(event).GET('/v1/admin/session');
	if (data) return true;
	return response.status !== 404 && Boolean(readAdminToken(event.cookies));
}
