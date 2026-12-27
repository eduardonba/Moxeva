import { callApi } from '#lib/api/browser.js';

/**
 * Avisa a API de que alguém abriu a proposta. Só conta quando a página aparece de verdade: prévias
 * de mensagem não executam nada, e uma aba escondida ou pré-carregada ainda não foi vista. Uma falha
 * não atrapalha quem está lendo. Devolve como desistir.
 */
export function countView(token: string): () => void {
	const events = ['visibilitychange', 'prerenderingchange'];
	const stop = () => events.forEach((name) => document.removeEventListener(name, check));
	function check() {
		const { prerendering } = document as Document & { prerendering?: boolean };
		if (prerendering || document.visibilityState !== 'visible') return;
		stop();
		void callApi('/public/proposals/viewed', { method: 'POST', body: { token } });
	}
	events.forEach((name) => document.addEventListener(name, check));
	check();
	return stop;
}
