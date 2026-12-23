import { chromium, type BrowserContextOptions, type FullConfig, type Page } from '@playwright/test';

const PATIENCE_MS = 5 * 60_000;

/**
 * Usa o navegador e os servidores uma vez antes dos testes. Num disco lento e ocupado, o primeiro
 * uso de cada um chega a passar de um minuto, e esse tempo sairia do prazo dos primeiros testes.
 */
export async function warmUp(
	config: FullConfig,
	visit: (page: Page) => Promise<void>,
	options: BrowserContextOptions = {}
): Promise<void> {
	const started = Date.now();
	const browser = await chromium.launch({ timeout: PATIENCE_MS });
	try {
		const { baseURL } = config.projects[0]?.use ?? {};
		const page = await browser.newPage({ ...options, baseURL });
		page.setDefaultTimeout(PATIENCE_MS);
		await visit(page);
	} finally {
		await browser.close();
	}
	console.log(`Aquecimento: ${Math.round((Date.now() - started) / 1000)} s`);
}
