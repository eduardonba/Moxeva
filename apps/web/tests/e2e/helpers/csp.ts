import type { Page } from '@playwright/test';

/**
 * Começa a coletar violações de CSP da página: mensagens de console que citam a
 * política e eventos `securitypolicyviolation`. Chamar antes de `page.goto`.
 * Devolve uma função que lista o que foi coletado até o momento.
 */
export function collectCspViolations(page: Page): () => string[] {
	const violations: string[] = [];

	page.on('console', (message) => {
		if (message.text().includes('Content Security Policy')) violations.push(message.text());
	});

	void page.exposeFunction('__reportCspViolation', (description: string) => {
		violations.push(description);
	});
	void page.addInitScript(() => {
		document.addEventListener('securitypolicyviolation', (event) => {
			const report = (window as unknown as { __reportCspViolation?: (d: string) => void })
				.__reportCspViolation;
			report?.(`${event.violatedDirective} bloqueou ${event.blockedURI || 'inline'}`);
		});
	});

	return () => [...violations];
}
