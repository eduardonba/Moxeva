import type { RequestEvent } from '@sveltejs/kit';
import { describeChange } from '#lib/features/billing/plan.js';
import { apiFor } from '#lib/server/api/client.js';
import { hasConfirmed, notice, refusal } from '#lib/server/api/notice.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { Actions, PageServerLoad } from './$types';

/** Todos da empresa veem o plano e o uso. Só o Dono troca, e quem barra é a API. */
export const load: PageServerLoad = async (event) => {
	const api = apiFor(event);
	const [plans, subscription] = await Promise.all([
		api.GET('/v1/plans'),
		api.GET('/v1/t/{slug}/subscription', { params: { path: { slug: event.params.slug } } })
	]);
	if (!subscription.data) failLoad(event, subscription);
	if (!plans.data) failLoad(event, plans);
	return { plans: plans.data, subscription: subscription.data };
};

function planFrom(data: FormData): string | undefined {
	const plan = data.get('plan');
	return typeof plan === 'string' && plan ? plan : undefined;
}

async function change(event: RequestEvent<{ slug: string }>, plan: string) {
	const result = await apiFor(event).PUT('/v1/t/{slug}/subscription', {
		params: { path: { slug: event.params.slug } },
		body: { plan }
	});
	return notice(event, result, 'plano', result.data ? describeChange(result.data, plan) : '');
}

export const actions: Actions = {
	subir: async (event) => {
		const plan = planFrom(await event.request.formData());
		return plan ? change(event, plan) : refusal('plano', 400);
	},
	descer: async (event) => {
		const data = await event.request.formData();
		const plan = planFrom(data);
		if (!plan) return refusal('plano', 400);
		return hasConfirmed(data) ? change(event, plan) : { place: 'plano' as const, confirming: plan };
	},
	desistir: async (event) => {
		const api = apiFor(event);
		const params = { path: { slug: event.params.slug } };
		const result = await api.DELETE('/v1/t/{slug}/subscription/next', { params });
		if (result.error) return notice(event, result, 'plano', '');
		// A troca pode ter acabado de valer: quem diz em que plano a empresa ficou é a API.
		const { data } = await api.GET('/v1/t/{slug}/subscription', { params });
		const plan = data ? ` A empresa está no plano ${data.plan.name}.` : '';
		return notice(event, result, 'plano', `Não há troca de plano marcada.${plan}`);
	}
};
