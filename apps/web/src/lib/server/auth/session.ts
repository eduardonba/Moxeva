import type { RequestEvent } from '@sveltejs/kit';
import type { components } from '#lib/api/schema.js';
import { homePath } from '#lib/features/tenants/home.js';
import { apiFor } from '#lib/server/api/client.js';
import { readSessionToken } from './cookie.js';

export type Account = components['schemas']['Account'];

export type SessionState =
	| { kind: 'anonymous' }
	| { kind: 'active'; me: Account }
	/** Há um cookie, mas a API não respondeu: não dá para dizer se a pessoa entrou. */
	| { kind: 'unavailable' };

type SessionEvent = Pick<RequestEvent, 'cookies' | 'getClientAddress' | 'request' | 'url'>;

export async function loadSession(
	event: SessionEvent,
	fetchFn: typeof fetch = fetch
): Promise<SessionState> {
	if (!readSessionToken(event.cookies)) return { kind: 'anonymous' };
	const { data, response } = await apiFor(event, fetchFn).GET('/v1/me');
	if (data) return { kind: 'active', me: data };
	// O cookie recusado fica: apagá-lo aqui poderia apagar o novo, se esta resposta chegasse depois
	// de um login ou troca de senha feitos ao mesmo tempo. O próximo login o substitui.
	return response.status === 401 ? { kind: 'anonymous' } : { kind: 'unavailable' };
}

/** Destino de quem acabou de entrar. Chame depois de guardar o cookie novo. */
export async function homeAfterSignIn(
	event: SessionEvent,
	fetchFn: typeof fetch = fetch
): Promise<string> {
	const session = await loadSession(event, fetchFn);
	return session.kind === 'active' ? homePath(session.me) : '/empresas';
}
