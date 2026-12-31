import { requireAdministrator } from '#lib/server/auth/admin.js';
import type { LayoutServerLoad } from './$types';

/**
 * A API diz quem administra. Para os outros, a página de erro é a da raiz, a mesma de um endereço
 * que não existe: nada nesta pasta pode ter uma própria.
 */
export const load: LayoutServerLoad = async (event) => {
	// Ler o endereço repete a carga a cada página: quem perdeu o acesso não passa da próxima.
	void event.url.pathname;
	return { admin: await requireAdministrator(event) };
};
