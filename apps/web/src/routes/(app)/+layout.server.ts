import { requireMe } from '#lib/server/auth/require.js';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = ({ locals }) => ({ me: requireMe(locals) });
