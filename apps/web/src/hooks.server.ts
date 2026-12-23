import { redirect } from '@sveltejs/kit';
// No SvelteKit 3 os tipos de hooks ficam em '@sveltejs/kit/hooks'.
import type { Handle, ServerInit } from '@sveltejs/kit/hooks';
import { loginPath } from '#lib/server/api/problem.js';
import { loadSession } from '#lib/server/auth/session.js';
import { checkAddressHeader } from '#lib/server/client-address.js';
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

/**
 * Páginas abertas por um link de e-mail: o endereço delas contém o token. `strict-origin` entrega
 * só o domínio, nunca o caminho nem o token. `no-referrer` faria o navegador enviar
 * `Origin: null` nos formulários, e a proteção contra CSRF os recusaria.
 */
const TOKEN_ROUTES = new Set(['/(auth)/cadastro/confirmar', '/(auth)/recuperar-senha/nova']);

const inGroup = (routeId: string | null, group: string) =>
	routeId === `/${group}` || Boolean(routeId?.startsWith(`/${group}/`));

export const init: ServerInit = () => checkAddressHeader(process.env);

export const handle: Handle = async ({ event, resolve }) => {
	const routeId = event.route.id;
	const isPrivate = inGroup(routeId, '(app)');
	const isAccount = isPrivate || inGroup(routeId, '(auth)');

	// Só quem mostra algo diferente para quem entrou paga a consulta à API.
	event.locals.session =
		isAccount || routeId === '/' ? await loadSession(event) : { kind: 'anonymous' };
	if (isPrivate && event.locals.session.kind === 'anonymous') {
		redirect(303, loginPath(event.url));
	}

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
	if (isAccount) response.headers.set('Cache-Control', 'private, no-store');
	if (routeId && TOKEN_ROUTES.has(routeId)) {
		response.headers.set('Referrer-Policy', 'strict-origin');
	}
	return response;
};
