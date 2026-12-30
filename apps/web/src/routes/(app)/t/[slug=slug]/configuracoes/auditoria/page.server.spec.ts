import { isHttpError, isRedirect } from '@sveltejs/kit';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { auditPage, ENTRY_ID, TARGET_ID } from '#lib/features/audit/audit.fixture.js';
import { problem, serverEvent, thrown } from '../../../../../../test/server-event.js';
import { load } from './+page.server.js';

const PATH = '/configuracoes/auditoria';
const permissions = ['audit.read'];

afterEach(() => vi.unstubAllGlobals());

describe('auditoria', () => {
	it('quem não pode ver recebe 403, sem nem pedir', async () => {
		const { event, send } = serverEvent(PATH, () => Response.json(auditPage()), {
			permissions: ['tenant.update', 'members.read']
		});
		expect(isHttpError(await thrown(load(event)), 403)).toBe(true);
		expect(send).not.toHaveBeenCalled();
	});

	it('repassa os filtros com os nomes da API', async () => {
		const search = `?pessoa=${ENTRY_ID}&assunto=budgets&de=2027-01-01&ate=2027-01-31&antes=${TARGET_ID}`;
		const { event, sent } = serverEvent(PATH + search, () => Response.json(auditPage()), {
			permissions
		});
		expect(await load(event)).toMatchObject({ query: { subject: 'budgets' }, audit: auditPage() });
		expect(await sent()).toEqual([
			[
				'GET',
				`/audit?actor=${ENTRY_ID}&subject=budgets&from=2027-01-01&to=2027-01-31&before=${TARGET_ID}`,
				null
			]
		]);
	});

	it('sem filtros, não manda nenhum', async () => {
		const { event, sent } = serverEvent(`${PATH}?assunto=`, () => Response.json(auditPage()), {
			permissions
		});
		await load(event);
		expect(await sent()).toEqual([['GET', '/audit', null]]);
	});

	it.each([
		['actor', `antes=${TARGET_ID}`],
		['before', `pessoa=${ENTRY_ID}`]
	])('%s que não existe na empresa: abre sem ele', async (field, kept) => {
		const refused = () =>
			problem(422, 'validation', { errors: [{ field, code: 'unknown', message: '' }] });
		const search = `?pessoa=${ENTRY_ID}&assunto=team&antes=${TARGET_ID}`;
		const { event } = serverEvent(PATH + search, refused, { permissions });
		const cause = await thrown(load(event));
		if (!isRedirect(cause)) return expect.unreachable();
		expect(cause.status).toBe(303);
		const { pathname, searchParams } = new URL(cause.location, 'https://app.exemplo');
		expect(pathname).toBe(`/t/atelie-lume${PATH}`);
		expect([...searchParams].map((pair) => pair.join('=')).sort()).toEqual(
			['assunto=team', kept].sort()
		);
	});

	it('outra recusa não vira redirecionamento', async () => {
		const { event } = serverEvent(PATH, () => problem(422, 'validation'), { permissions });
		expect(isHttpError(await thrown(load(event)), 503)).toBe(true);
	});

	it('datas trocadas: o erro volta com o que foi escolhido, sem pedir a lista', async () => {
		const search = `?pessoa=${ENTRY_ID}&de=2027-01-31&ate=2027-01-01`;
		const { event, send } = serverEvent(PATH + search, () => Response.json(auditPage()), {
			permissions
		});
		expect(await load(event)).toMatchObject({
			query: { person: ENTRY_ID, from: '2027-01-31', to: '2027-01-01' },
			dateError: 'O fim precisa ser depois do começo, ou no mesmo dia.'
		});
		expect(send).not.toHaveBeenCalled();
	});
});
