import { expect, test } from '@playwright/test';
import { PROD_URL } from './helpers/servers.js';

test('o HTML já chega com o tema do cookie (sem piscar)', async ({ request }) => {
	const response = await request.get(`${PROD_URL}/`, {
		headers: { cookie: 'moxeva-theme=dark' }
	});
	expect(await response.text()).toContain('data-theme="dark"');
});

test('escolher "Escuro" e recarregar mantém o tema', async ({ page }) => {
	await page.goto(`${PROD_URL}/`);
	// O seletor só responde depois da hidratação: espera os scripts carregarem antes do clique.
	await page.waitForLoadState('networkidle');
	await page.getByRole('radio', { name: 'Escuro' }).click();
	await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
	await page.reload();
	await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
	await expect(page.getByRole('radio', { name: 'Escuro' })).toHaveAttribute('aria-checked', 'true');
});

test('o catálogo não existe no build de produção', async ({ request }) => {
	expect((await request.get(`${PROD_URL}/dev/ui`)).status()).toBe(404);
	expect((await request.get(`${PROD_URL}/dev/ui/shell`)).status()).toBe(404);
});
