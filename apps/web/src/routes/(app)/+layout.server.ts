import { requireMe } from '#lib/server/auth/require.js';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = ({ locals, url }) => {
	// Ler o endereço repete a carga a cada página. Sem isto, uma aba aberta continuaria com a lista
	// antiga depois de uma empresa ser criada ou renomeada em outra.
	void url.pathname;
	return { me: requireMe(locals) };
};
