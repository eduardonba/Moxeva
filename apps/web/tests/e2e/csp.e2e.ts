import { expect, test } from '@playwright/test';
import { collectCspViolations } from './helpers/csp.js';
import { PROD_URL } from './helpers/servers.js';

test('página inicial sem violação de CSP', async ({ page }) => {
	const violations = await collectCspViolations(page);
	await page.goto(`${PROD_URL}/`);
	await page.waitForLoadState('networkidle');
	expect(violations()).toEqual([]);
});
