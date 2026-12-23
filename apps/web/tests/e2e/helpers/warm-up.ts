import type { FullConfig } from '@playwright/test';
import { warmUp } from '../../warm-up.js';
import { CATALOG_URL } from './servers.js';

/** Abre os dois servidores. O gráfico do catálogo é o que mais demora: é baixado sob demanda. */
export default (config: FullConfig) =>
	warmUp(config, async (page) => {
		await page.goto('/');
		await page.goto(`${CATALOG_URL}/dev/ui`);
		await page.locator('svg[aria-label]').first().waitFor();
	});
