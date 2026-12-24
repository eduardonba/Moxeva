import { apiFor } from '#lib/server/api/client.js';
import { notice, refusal } from '#lib/server/api/notice.js';
import { isSlug } from '#lib/utils/slug.js';
import type { Actions } from './$types';

export const actions: Actions = {
	sair: async (event) => {
		const slug = (await event.request.formData()).get('slug');
		if (typeof slug !== 'string' || !isSlug(slug)) return refusal('empresas', 400);
		const result = await apiFor(event).POST('/v1/t/{slug}/leave', { params: { path: { slug } } });
		return notice(event, result, 'empresas', 'Você saiu da empresa');
	}
};
