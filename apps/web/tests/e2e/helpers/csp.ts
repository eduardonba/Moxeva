import type { Page } from '@playwright/test';

/**
 * Começa a coletar violações de CSP da página: mensagens de console que citam a
 * política e eventos `securitypolicyviolation`. Esperar por ela antes de `page.goto`: uma página
 * aberta antes disso teria violações que ninguém viu.
 * Devolve uma função que lista o que foi coletado até o momento.
 */
export async function collectCspViolations(page: Page): Promise<() => string[]> {
	const violations: string[] = [];

	page.on('console', (message) => {
		if (message.text().includes('Content Security Policy')) violations.push(message.text());
	});

	await page.exposeFunction('__reportCspViolation', (description: string) => {
		violations.push(description);
	});
	await page.addInitScript(() => {
		document.addEventListener('securitypolicyviolation', (event) => {
			const report = (window as unknown as { __reportCspViolation?: (d: string) => void })
				.__reportCspViolation;
			report?.(`${event.violatedDirective} bloqueou ${event.blockedURI || 'inline'}`);
		});
	});

	return () => [...violations];
}
