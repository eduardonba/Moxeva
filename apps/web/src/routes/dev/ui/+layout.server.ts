import { error } from '@sveltejs/kit';
import { dev } from '$app/env';
import { UI_CATALOG } from '$app/env/private';
import { isCatalogEnabled } from '#lib/server/catalog.js';
import type { LayoutServerLoad } from './$types';

/** /dev/ui e /dev/ui/shell só existem em `pnpm dev` ou com UI_CATALOG=enabled (testes E2E). */
export const load: LayoutServerLoad = () => {
	if (!isCatalogEnabled(dev, UI_CATALOG)) error(404, 'Not Found');
	return {};
};
