// No SvelteKit 3 os tipos de hooks ficam em '@sveltejs/kit/hooks'.
import type { Handle } from '@sveltejs/kit/hooks';
import { applyThemePlaceholder, THEME_COOKIE } from '#lib/theme/theme.js';

/**
 * Headers de segurança aplicados a todas as respostas do SvelteKit.
 * A CSP é configurada em vite.config.ts (opção csp do SvelteKit).
 * O HSTS é aplicado pelo proxy TLS em produção.
 */
const SECURITY_HEADERS: Record<string, string> = {
	'X-Content-Type-Options': 'nosniff',
	'Referrer-Policy': 'strict-origin-when-cross-origin',
	'Permissions-Policy': 'camera=(), microphone=(), geolocation=(), payment=(), usb=()',
	'Cross-Origin-Opener-Policy': 'same-origin',
	'X-Frame-Options': 'DENY'
};

export const handle: Handle = async ({ event, resolve }) => {
	// O tema vem do cookie e é escrito no <html> antes do envio: sem piscar e sem script inline.
	const theme = event.cookies.get(THEME_COOKIE);
	const response = await resolve(event, {
		transformPageChunk: ({ html }) => applyThemePlaceholder(html, theme),
		// Pré-carrega só o arquivo latino da Inter, usado em toda página.
		preload: ({ type, path }) => type === 'font' && path.includes('latin-wght-normal')
	});
	for (const [name, value] of Object.entries(SECURITY_HEADERS)) {
		response.headers.set(name, value);
	}
	return response;
};
