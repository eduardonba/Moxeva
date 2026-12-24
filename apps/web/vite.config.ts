import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';
import { playwright } from '@vitest/browser-playwright';
import adapter from '@sveltejs/adapter-node';
import { sveltekit } from '@sveltejs/kit/vite';

export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			adapter: adapter(),
			// CSP com nonce/hash gerados pelo SvelteKit. Sem 'unsafe-inline' em scripts nem em blocos <style>.
			csp: {
				mode: 'auto',
				directives: {
					'default-src': ['self'],
					'script-src': ['self'],
					'style-src': ['self'],
					// Só atributos style="…" (anunciador de rotas do SvelteKit, inputs ocultos do bits-ui).
					// Blocos <style> e scripts continuam sem 'unsafe-inline'. Ver ADR-0016.
					'style-src-attr': ['unsafe-inline'],
					'img-src': ['self', 'data:', 'blob:'],
					'font-src': ['self'],
					'connect-src': ['self'],
					'form-action': ['self'],
					'base-uri': ['self'],
					'frame-ancestors': ['none'],
					'object-src': ['none']
				}
			}
		})
	],
	// Ícones vêm por import profundo (phosphor-svelte/lib/X). Pré-empacotar o pacote fazia o Vite
	// reotimizar e recarregar a página a cada ícone novo, quebrando a rodada de testes em curso.
	// O LayerChart só aparece num import() dinâmico (LazyLineChart). Sem o include, o Vite o
	// descobre tarde e recarrega a página no meio da rodada.
	optimizeDeps: { exclude: ['phosphor-svelte'], include: ['layerchart'] },
	test: {
		expect: { requireAssertions: true },
		projects: [
			{
				extends: './vite.config.ts',
				test: {
					name: 'client',
					// As abas dividem um só navegador, e os cliques de uma esperam pelos das outras: com os
					// arquivos juntos, um clique levava até 28 s; um por vez, quase sempre menos de 0,5 s.
					fileParallelism: false,
					browser: {
						enabled: true,
						// Em máquina carregada o Chromium passou de 60s (padrão) e até de 120s para conectar.
						connectTimeout: 300_000,
						provider: playwright(),
						instances: [{ browser: 'chromium', headless: true }]
					},
					include: ['src/**/*.svelte.{test,spec}.{js,ts}'],
					exclude: ['src/lib/server/**'],
					setupFiles: ['src/test/setup-browser.ts']
				}
			},

			{
				extends: './vite.config.ts',
				test: {
					name: 'server',
					environment: 'node',
					include: ['src/**/*.{test,spec}.{js,ts}'],
					exclude: ['src/**/*.svelte.{test,spec}.{js,ts}']
				}
			}
		]
	}
});
