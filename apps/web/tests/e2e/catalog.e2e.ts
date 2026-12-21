import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { collectCspViolations } from './helpers/csp.js';
import { CATALOG_URL } from './helpers/servers.js';

const WCAG_TAGS = ['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa'];

async function setTheme(page: Page, theme: 'light' | 'dark') {
	await page.context().addCookies([{ name: 'moxeva-theme', value: theme, url: CATALOG_URL }]);
}

for (const theme of ['light', 'dark'] as const) {
	test(`catálogo sem violações de acessibilidade no tema ${theme}`, async ({ page }) => {
		await setTheme(page, theme);
		await page.goto(`${CATALOG_URL}/dev/ui`);
		await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
		await expect(page.locator('svg[aria-label]').first()).toBeVisible();

		const results = await new AxeBuilder({ page }).withTags(WCAG_TAGS).analyze();
		expect(
			results.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(', ')}`)
		).toEqual([]);
	});
}

test('catálogo sem violação de CSP, inclusive nas camadas flutuantes', async ({ page }) => {
	const violations = collectCspViolations(page);
	await page.goto(`${CATALOG_URL}/dev/ui`);
	await page.waitForLoadState('networkidle');

	await page.getByRole('button', { name: 'Abrir diálogo' }).click();
	await expect(page.getByRole('dialog')).toBeVisible();
	await page.keyboard.press('Escape');

	await page.getByRole('combobox', { name: 'Status da proposta' }).click();
	await expect(page.getByRole('listbox')).toBeVisible();
	await page.keyboard.press('Escape');

	await page.getByRole('button', { name: 'Mostrar toast' }).click();
	await expect(page.getByText('Proposta enviada')).toBeVisible();

	expect(violations()).toEqual([]);
});

for (const width of [375, 768, 1280]) {
	test(`AppShell de exemplo sem rolagem horizontal a ${width}px`, async ({ page }) => {
		await page.setViewportSize({ width, height: 800 });
		await page.goto(`${CATALOG_URL}/dev/ui/shell`);
		await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
		const overflow = await page.evaluate(
			() => document.documentElement.scrollWidth - window.innerWidth
		);
		expect(overflow).toBeLessThanOrEqual(0);
	});
}

test('movimento reduzido zera as durações', async ({ browser }) => {
	// O minificador pode escrever 0ms como 0s: compara o valor, não o texto.
	const context = await browser.newContext({ reducedMotion: 'reduce' });
	const page = await context.newPage();
	await page.goto(`${CATALOG_URL}/dev/ui`);
	const duration = await page.evaluate(() =>
		getComputedStyle(document.documentElement).getPropertyValue('--duration-base').trim()
	);
	expect(duration).toMatch(/^0m?s$/);
	await context.close();
});
