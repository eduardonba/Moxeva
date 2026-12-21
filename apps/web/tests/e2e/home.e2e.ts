import { expect, test } from '@playwright/test';

test('página inicial responde com headers de segurança', async ({ page }) => {
	const response = await page.goto('/');
	expect(response?.status()).toBe(200);

	const headers = response?.headers() ?? {};
	expect(headers['content-security-policy']).toContain("frame-ancestors 'none'");
	expect(headers['content-security-policy']).not.toContain('unsafe-inline');
	expect(headers['x-content-type-options']).toBe('nosniff');
	expect(headers['x-frame-options']).toBe('DENY');

	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Gestão comercial');
});
