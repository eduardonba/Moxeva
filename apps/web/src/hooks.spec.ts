import { describe, expect, it, vi } from 'vitest';
import { ADMIN_GATE } from '#lib/config/admin-gate.js';
import { reroute } from './hooks.js';

vi.mock('$app/env', () => ({ browser: false }));

const at = async (path: string, status: number) => {
	const fetchFn = vi.fn<typeof fetch>(() => Promise.resolve(new Response(null, { status })));
	const to = await reroute({ url: new URL(`https://app.exemplo${path}`), fetch: fetchFn });
	return { to, asked: fetchFn.mock.calls.map(([target]) => target) };
};

describe('reroute', () => {
	it.each(['/admin', '/admin/', '/admin/empresas/x', '/%61dmin/entrar', '/admin/%25'])(
		'%s só existe para quem administra',
		async (path) => {
			expect(await at(path, 404)).toEqual({ to: ADMIN_GATE, asked: [ADMIN_GATE] });
			expect(await at(path, 204)).toEqual({ to: undefined, asked: [ADMIN_GATE] });
		}
	);

	it.each(['/', '/administracao', '/t/admin', '/admin%', '/%2561dmin', ADMIN_GATE])(
		'%s segue sem perguntar',
		async (path) => {
			expect(await at(path, 404)).toEqual({ to: undefined, asked: [] });
		}
	);
});
