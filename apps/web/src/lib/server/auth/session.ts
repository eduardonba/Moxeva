import type { RequestEvent } from '@sveltejs/kit';
import type { components } from '#lib/api/schema.js';
import { apiFor } from '#lib/server/api/client.js';
import { clearSessionCookie, readSessionToken } from './cookie.js';

export type Me = components['schemas']['Me'];

export type SessionState =
	| { kind: 'anonymous' }
	| { kind: 'active'; me: Me }
	/** Há um cookie, mas a API não respondeu: não dá para dizer se a pessoa entrou. */
	| { kind: 'unavailable' };

export async function loadSession(
	event: Pick<RequestEvent, 'cookies' | 'getClientAddress' | 'request' | 'url'>,
	fetchFn: typeof fetch = fetch
): Promise<SessionState> {
	if (!readSessionToken(event.cookies)) return { kind: 'anonymous' };
	const { data, response } = await apiFor(event, fetchFn).GET('/v1/me');
	if (data) return { kind: 'active', me: data };
	if (response.status !== 401) return { kind: 'unavailable' };
	clearSessionCookie(event.cookies);
	return { kind: 'anonymous' };
}
