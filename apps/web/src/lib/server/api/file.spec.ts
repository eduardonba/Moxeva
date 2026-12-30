import { readFileSync } from 'node:fs';
import { isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { GET as budgetPdf } from '../../../routes/(app)/t/[slug=slug]/orcamentos/[id=uuid]/pdf/+server.js';
import { GET as proposalPdf } from '../../../routes/(app)/t/[slug=slug]/propostas/[id=uuid]/pdf/+server.js';
import { GET as clientLogo } from '../../../routes/p/[token]/logo/+server.js';
import { GET as clientPdf } from '../../../routes/p/[token]/pdf/+server.js';
import { problem, RECORD_ID, serverEvent, thrown } from '../../../test/server-event.js';

const TOKEN = 'a/b?c='.padEnd(43, 'x');

const file = () =>
	new Response('%PDF-1.7', {
		headers: {
			'content-type': 'application/pdf',
			'content-disposition': 'attachment; filename="proposta-12.pdf"',
			'set-cookie': '__Host-sid=outra',
			'x-request-id': 'interno',
			'cache-control': 'public, max-age=60',
			server: 'interno'
		}
	});

const ROUTES = [
	['do orçamento', budgetPdf, 'GET', `/v1/t/atelie-lume/budgets/${RECORD_ID}/pdf`, ''],
	['da proposta', proposalPdf, 'GET', `/v1/t/atelie-lume/proposals/${RECORD_ID}/pdf`, ''],
	['pelo link', clientPdf, 'POST', '/v1/public/proposals/pdf', JSON.stringify({ token: TOKEN })],
	['da logo', clientLogo, 'POST', '/v1/public/proposals/logo', JSON.stringify({ token: TOKEN })]
] as const;

/** Só o que as quatro rotas usam, para chamar qualquer uma do mesmo jeito. */
type Route = (event: never) => Promise<Response>;

function ask(route: unknown, response: () => Response, path = '/orcamentos/1/pdf') {
	const { event, send } = serverEvent(path, response);
	Object.assign((event as { params: object }).params, { token: TOKEN });
	return { send, reply: () => (route as Route)(event) };
}

afterEach(() => vi.unstubAllGlobals());

describe('entrega de arquivos', () => {
	it.each(ROUTES)('entrega o arquivo %s', async (_, route, method, path, body) => {
		const { send, reply } = ask(route, file);
		const response = await reply();
		expect(response.status).toBe(200);
		expect(Object.fromEntries(response.headers)).toEqual({
			'content-type': 'application/pdf',
			'content-disposition': 'attachment; filename="proposta-12.pdf"',
			'cache-control': 'private, no-store'
		});
		expect(await response.text()).toBe('%PDF-1.7');
		const [request] = send.mock.calls[0];
		expect([request.method, new URL(request.url).pathname]).toEqual([method, path]);
		expect(request.url).not.toContain(encodeURIComponent(TOKEN));
		expect(await request.text()).toBe(body);
	});

	it.each([
		[problem(404, 'not-found'), 404, 'Isto não existe mais ou você não tem mais acesso.'],
		[
			problem(404, 'invalid-link'),
			404,
			'Este link não vale mais. Peça um novo para quem enviou a proposta.'
		],
		[problem(409, 'proposal-draft'), 409, 'Gere o link antes de baixar o PDF.'],
		[
			Response.json(
				{ type: 'rate-limited', title: '', status: 429 },
				{ status: 429, headers: { 'retry-after': '40' } }
			),
			429,
			'Tentativas demais. Tente de novo em 1 minuto.'
		],
		[problem(503, 'busy'), 503, 'Muitos PDFs sendo gerados agora. Tente de novo em instantes.'],
		[
			problem(500, 'internal'),
			503,
			'Não foi possível concluir agora. Tente de novo em alguns instantes.'
		]
	])('mostra uma página quando a API recusa: %#', async (response, status, message) => {
		const cause = await thrown(ask(proposalPdf, () => response).reply());
		expect(isHttpError(cause) && [cause.status, cause.body.message]).toEqual([status, message]);
	});

	it('sessão encerrada: depois de entrar, volta para a página, e não para o arquivo', async () => {
		const { reply } = ask(
			budgetPdf,
			() => problem(401, 'unauthenticated'),
			`/orcamentos/${RECORD_ID}/pdf`
		);
		const cause = await thrown(reply());
		expect(isRedirect(cause) && cause.location).toBe(
			`/entrar?voltar=${encodeURIComponent(`/t/atelie-lume/orcamentos/${RECORD_ID}`)}`
		);
	});
});

/** Uma rota de arquivo não usa as páginas de erro do site: o SvelteKit mostra esta. */
describe('página de erro dos arquivos', () => {
	const html = readFileSync(new URL('../../../error.html', import.meta.url), 'utf8');

	it('é em português, diz o motivo e não carrega nada de fora', () => {
		expect(html).toContain('<html lang="pt-BR">');
		expect(html).toContain('%sveltekit.error.message%');
		expect(html).not.toMatch(/<script|<link|https?:/);
	});
});
