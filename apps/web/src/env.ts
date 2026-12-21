import { defineEnvVars } from '@sveltejs/kit/env';

/** Endereço padrão da API no desenvolvimento local (ver .env.example). */
const LOCAL_API_URL = 'http://127.0.0.1:8080';

/**
 * Variáveis de ambiente do SvelteKit 3, validadas quando o servidor inicia.
 * Todas são privadas (só existem no servidor): o navegador nunca fala direto com a API.
 */
export const variables = defineEnvVars({
	API_INTERNAL_URL: {
		description: 'URL interna da API Rust, acessível só pelo servidor SvelteKit (BFF).',
		schema: (value) => {
			const url = new URL(value?.trim() || LOCAL_API_URL);
			if (url.protocol !== 'http:' && url.protocol !== 'https:') {
				throw new Error('API_INTERNAL_URL deve usar http ou https');
			}
			if (url.pathname !== '/' || url.search || url.hash || url.username || url.password) {
				throw new Error('API_INTERNAL_URL deve conter apenas protocolo, host e porta');
			}
			return url.origin;
		}
	},
	BFF_API_TIMEOUT_MS: {
		description: 'Tempo máximo, em milissegundos, de uma chamada do BFF à API.',
		schema: (value) => {
			if (value === undefined || value.trim() === '') return 15_000;
			const ms = Number(value);
			if (!Number.isInteger(ms) || ms < 100 || ms > 120_000) {
				throw new Error('BFF_API_TIMEOUT_MS deve ser um inteiro entre 100 e 120000');
			}
			return ms;
		}
	},
	UI_CATALOG: {
		description:
			'Liga o catálogo /dev/ui fora do modo dev (só para testes E2E). Nunca usar em produção.',
		schema: (value) => (value?.trim() === 'enabled' ? 'enabled' : undefined)
	}
});
