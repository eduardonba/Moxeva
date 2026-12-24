import { isActionFailure, isHttpError, type Cookies } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { actions, load } from './+page.server.js';

type LoadEvent = Parameters<typeof load>[0];
type ActionEvent = Parameters<typeof actions.default>[0];

const url = new URL('https://app.exemplo/t/atelie-lume/configuracoes');
const tenant = { slug: 'atelie-lume', name: 'Ateliê Lume', role: 'owner' };

const runLoad = (permissions: string[]) =>
	load({ parent: () => Promise.resolve({ tenant: { ...tenant, permissions } }) } as LoadEvent);

function submit(name: string, response: Response) {
	const send = vi.fn<typeof fetch>(() => Promise.resolve(response));
	vi.stubGlobal('fetch', send);
	const event = {
		url,
		params: { slug: 'atelie-lume' },
		cookies: { get: () => 'a1'.repeat(32) } as unknown as Cookies,
		getClientAddress: () => '203.0.113.9',
		request: new Request(url, { method: 'POST', body: new URLSearchParams({ name }) })
	};
	return { send, result: actions.default(event as unknown as ActionEvent) };
}

afterEach(() => vi.unstubAllGlobals());

describe('configurações da empresa', () => {
	it('quem pode alterar recebe o formulário com o nome atual', async () => {
		const data = await runLoad(['tenant.update']);
		expect(data).toMatchObject({ form: { data: { name: 'Ateliê Lume' } } });
	});

	it('quem não pode alterar recebe 403, sem o formulário', async () => {
		const refused = await Promise.resolve(runLoad(['members.read'])).catch(
			(cause: unknown) => cause
		);
		expect(isHttpError(refused, 403)).toBe(true);
	});

	it('renomeia a empresa do endereço', async () => {
		const renamed = Response.json({ ...tenant, name: 'Lume', permissions: [] });
		const { send, result } = submit('  Lume ', renamed);
		expect(await result).toMatchObject({
			form: { message: { kind: 'success', text: 'Nome da empresa atualizado' } }
		});
		const request = send.mock.calls[0]?.[0] as Request;
		expect([request.method, new URL(request.url).pathname]).toEqual(['PATCH', '/v1/t/atelie-lume']);
		expect(await request.json()).toEqual({ name: 'Lume' });
	});

	// A tela já esconde o formulário, mas quem decide é a API: a função pode ter mudado agora.
	it('a recusa da API volta como erro do formulário', async () => {
		const forbidden = { type: 'forbidden', title: 'Sem permissão', status: 403 };
		const { result } = submit('Lume', Response.json(forbidden, { status: 403 }));
		const failure = await result;
		if (!isActionFailure(failure)) return expect.unreachable();
		expect(failure.status).toBe(403);
		expect(failure.data).toMatchObject({
			form: {
				valid: false,
				message: { kind: 'error', text: 'Sua função nesta empresa não permite fazer isso.' }
			}
		});
	});
});
