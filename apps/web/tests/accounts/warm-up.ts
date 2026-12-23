import type { FullConfig } from '@playwright/test';
import { warmUp } from '../warm-up.js';
import { clientIp, newEmail } from './helpers.js';

/** Pede um cadastro de verdade, para o site, a API e o banco também já terem sido usados. */
export default (config: FullConfig) =>
	warmUp(
		config,
		async (page) => {
			await page.goto('/cadastro');
			await page.getByLabel('E-mail').fill(newEmail());
			await page.getByRole('button', { name: 'Continuar' }).click();
			await page.getByRole('heading', { name: 'Confira seu e-mail' }).waitFor();
		},
		{ extraHTTPHeaders: { 'x-e2e-client-ip': clientIp() } }
	);
