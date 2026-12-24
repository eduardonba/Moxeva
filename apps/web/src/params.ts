import { defineParams } from '@sveltejs/kit/params';

const SLUG = /^[a-z0-9]+(-[a-z0-9]+)*$/;

export const params = defineParams({
	/**
	 * Endereço de empresa, no formato que a API gera. O texto vira parte do caminho da chamada à
	 * API: qualquer outra coisa é página não encontrada, sem chegar a ela.
	 */
	slug: (param) => (param.length >= 3 && param.length <= 50 && SLUG.test(param) ? param : undefined)
});
