import { expect, test } from '@playwright/test';

/** Separa o header CSP em diretivas: { 'script-src': "'self' 'nonce-…'", … }. */
function parseCsp(header: string): Record<string, string> {
	return Object.fromEntries(
		header
			.split(';')
			.map((part) => part.trim())
			.filter(Boolean)
			.map((part) => {
				const [name, ...values] = part.split(/\s+/);
				return [name, values.join(' ')];
			})
	);
}

test('página inicial responde com headers de segurança', async ({ page }) => {
	const response = await page.goto('/');
	expect(response?.status()).toBe(200);

	const headers = response?.headers() ?? {};
	const csp = parseCsp(headers['content-security-policy'] ?? '');
	expect(csp['frame-ancestors']).toBe("'none'");
	// Só atributos style podem ser inline (ADR-0016); scripts e blocos <style>, nunca.
	expect(csp['script-src']).not.toContain('unsafe-inline');
	expect(csp['script-src']).not.toContain('unsafe-eval');
	expect(csp['style-src']).not.toContain('unsafe-inline');
	expect(csp['style-src-attr']).toBe("'unsafe-inline'");
	expect(headers['x-content-type-options']).toBe('nosniff');
	expect(headers['x-frame-options']).toBe('DENY');

	await expect(page).toHaveTitle('Moxeva — Gestão comercial');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Moxeva');
});

for (const path of ['/conta', '/empresas', '/t/atelie-lume']) {
	test(`com a API fora do ar, ${path} mostra o erro em vez de pedir login`, async ({ page }) => {
		const response = await page.request.get(path, {
			headers: { cookie: `__Host-sid=${'a'.repeat(64)}` },
			maxRedirects: 0
		});
		expect(response.status()).toBe(503);
		const body = await response.text();
		expect(body).toContain('Moxeva');
		expect(body).toContain('Serviço indisponível no momento');
		// O cookie continua valendo: a queda é nossa, e não da sessão.
		expect(response.headers()['set-cookie'] ?? '').not.toContain('__Host-sid');
	});
}
