import { defineParams } from '@sveltejs/kit/params';
import { isSlug } from '#lib/utils/slug.js';
import { isUuid } from '#lib/utils/uuid.js';

export const params = defineParams({
	/** Fora do formato, é página não encontrada, sem chegar à API. */
	slug: (param) => (isSlug(param) ? param : undefined),
	uuid: (param) => (isUuid(param) ? param : undefined)
});
