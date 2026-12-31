import type { Reroute } from '@sveltejs/kit/hooks';
import { browser } from '$app/env';
import { ADMIN_GATE } from '#lib/config/admin-gate.js';

/**
 * Para quem não administra, `/admin` é uma rota que não existe, decidido antes de o SvelteKit
 * escolher a página. Depois disso já seria tarde: a barra no fim, os dados de uma página e os
 * métodos que ela não aceita têm respostas próprias, que diriam que o endereço existe.
 */
export const reroute: Reroute = async ({ url, fetch }) => {
	// No navegador, a página de destino pede os dados ao servidor, que passa por aqui.
	if (browser || !isAdminPath(url.pathname)) return;
	const { ok } = await fetch(ADMIN_GATE);
	return ok ? undefined : ADMIN_GATE;
};

/** Lê o endereço como o SvelteKit: `/%61dmin` também chega lá. */
function isAdminPath(pathname: string): boolean {
	try {
		return /^\/admin(\/|$)/.test(pathname.split('%25').map(decodeURI).join('%25'));
	} catch {
		// Malformado: ele o recusa sem procurar a página.
		return false;
	}
}
