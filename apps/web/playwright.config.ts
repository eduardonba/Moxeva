import { defineConfig } from '@playwright/test';
import { CATALOG_URL, NO_API_URL, PROD_URL } from './tests/e2e/helpers/servers.js';

// O build é feito antes (script test:e2e). Os dois servidores rodam o mesmo build com o
// servidor de produção do adapter-node: um com o catálogo /dev/ui ligado
// (UI_CATALOG=enabled) e outro exatamente como em produção.
const server = (url: string, extraEnv: Record<string, string> = {}) => ({
	command: 'node build',
	url,
	reuseExistingServer: false,
	env: {
		PORT: new URL(url).port,
		HOST: '127.0.0.1',
		ORIGIN: url,
		API_INTERNAL_URL: NO_API_URL,
		...extraEnv
	}
});

export default defineConfig({
	testDir: 'tests/e2e',
	testMatch: '**/*.e2e.{ts,js}',
	outputDir: 'test-results/e2e',
	globalSetup: './tests/e2e/helpers/warm-up.ts',
	// O limite por teste inclui abrir o Chromium, que passou de 30s (padrão) nesta máquina.
	// As verificações continuam com o limite padrão de 5s.
	timeout: 60_000,
	use: { baseURL: PROD_URL },
	webServer: [server(CATALOG_URL, { UI_CATALOG: 'enabled' }), server(PROD_URL)]
});
