import { parsePeriod } from '#lib/features/dashboard/dashboard.js';
import { apiFor } from '#lib/server/api/client.js';
import { readProblem } from '#lib/server/api/problem.js';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const period = parsePeriod(event.url.searchParams.get('periodo'));
	const { data, response, error } = await apiFor(event).GET('/v1/t/{slug}/dashboard', {
		params: { path: { slug: event.params.slug }, query: { period } }
	});
	// Sem o painel, o Início abre com um aviso: o resto do sistema não depende dele. Só uma sessão
	// encerrada tira a pessoa daqui.
	if (!data) readProblem(event, response, error);
	return { period, dashboard: data };
};
