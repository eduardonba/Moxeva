import { redirect } from '@sveltejs/kit';
import { apiFor } from '#lib/server/api/client.js';
import { clearSessionCookie } from '#lib/server/auth/cookie.js';
import type { Actions, PageServerLoad } from './$types';

/** Só o POST encerra a sessão: um link ou uma imagem em outro site não pode desconectar ninguém. */
export const load: PageServerLoad = () => redirect(303, '/');

export const actions: Actions = {
	default: async (event) => {
		const { response } = await apiFor(event).POST('/v1/auth/logout');
		if (!response.ok) console.error('logout sem confirmação da API', { status: response.status });
		// O cookie sai deste navegador mesmo que a API não tenha respondido.
		clearSessionCookie(event.cookies);
		redirect(303, '/');
	}
};
