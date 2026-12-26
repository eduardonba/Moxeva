import { defineConfig, devices } from '@playwright/test';
import { ACCOUNTS_API_URL, ACCOUNTS_URL } from './tests/accounts/servers.js';

/**
 * Contas de ponta a ponta: navegador, build de produção do web, API em Rust e PostgreSQL.
 * Precisa do Rust e do banco, por isso fica fora da suíte `playwright.config.ts`.
 */
export default defineConfig({
	testDir: 'tests/accounts',
	testMatch: '**/*.e2e.ts',
	outputDir: 'test-results/accounts',
	globalSetup: './tests/accounts/warm-up.ts',
	timeout: 90_000,
	expect: { timeout: 10_000 },
	// Um por vez: dois navegadores, a API e o banco disputam o disco, e um HD mecânico não dá conta.
	workers: 1,
	use: {
		// Identifica-se como um Chrome comum, e não HeadlessChrome: a lista de dispositivos usa isso.
		...devices['Desktop Chrome'],
		baseURL: ACCOUNTS_URL,
		trace: 'retain-on-failure'
	},
	webServer: [
		{
			command: 'node scripts/e2e-api.ts',
			url: `${ACCOUNTS_API_URL}/health/ready`,
			reuseExistingServer: false,
			// Pode incluir a compilação da API.
			timeout: 20 * 60_000,
			gracefulShutdown: { signal: 'SIGTERM', timeout: 5_000 }
		},
		{
			command: 'node build',
			url: `${ACCOUNTS_URL}/healthz`,
			reuseExistingServer: false,
			env: {
				PORT: new URL(ACCOUNTS_URL).port,
				HOST: 'localhost',
				ORIGIN: ACCOUNTS_URL,
				API_INTERNAL_URL: ACCOUNTS_API_URL,
				// O mesmo de compose.yaml: o padrão, 512 KB, recusaria um orçamento de 200 itens.
				BODY_SIZE_LIMIT: '1M',
				// Cada cenário se apresenta com um IP próprio: o limite por IP é real e compartilhado.
				ADDRESS_HEADER: 'x-e2e-client-ip'
			}
		}
	]
});
