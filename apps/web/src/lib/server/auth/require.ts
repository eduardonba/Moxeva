import { error } from '@sveltejs/kit';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import type { Account } from './session.js';

/**
 * Pessoa conectada, para as rotas de `(app)`. O hook já mandou entrar quem não tem sessão; se
 * ainda assim ela não está ativa, a API não respondeu. O erro sai daqui, e não do hook, para usar
 * a página de erro com a marca.
 */
export function requireMe(locals: App.Locals): Account {
	if (locals.session.kind !== 'active') error(503, UNAVAILABLE_MESSAGE);
	return locals.session.me;
}
