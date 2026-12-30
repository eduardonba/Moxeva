import { error, redirect } from '@sveltejs/kit';
import type { Problem } from '#lib/api/problem.js';
import { FORBIDDEN_MESSAGE } from '#lib/config/messages.js';
import type { AuditPage } from '#lib/features/audit/audit.js';
import { auditHref, readAuditQuery, type AuditQuery } from '#lib/features/audit/audit-query.js';
import { apiFor } from '#lib/server/api/client.js';
import { failLoad } from '#lib/server/api/problem.js';
import type { PageServerLoad } from './$types';

interface AuditData {
	query: AuditQuery;
	/** Vazio quando as datas não permitem procurar. */
	audit?: AuditPage;
	dateError?: string;
}

export const load: PageServerLoad = async (event): Promise<AuditData> => {
	const { tenant } = await event.parent();
	if (!tenant.permissions.includes('audit.read')) error(403, FORBIDDEN_MESSAGE);
	const query = readAuditQuery(event.url);
	if (query.from && query.to && query.to < query.from) {
		return { query, dateError: 'O fim precisa ser depois do começo, ou no mesmo dia.' };
	}
	const audit = await apiFor(event).GET('/v1/t/{slug}/audit', {
		params: {
			path: { slug: event.params.slug },
			query: {
				actor: query.person,
				subject: query.subject,
				from: query.from,
				to: query.to,
				before: query.before
			}
		}
	});
	if (audit.data) return { query, audit: audit.data };

	// Um registro que não é desta empresa: a lista abre sem ele.
	const refused = (audit.error as Problem | undefined)?.errors?.map(({ field }) => field) ?? [];
	const kept = {
		...query,
		...(refused.includes('actor') && { person: undefined }),
		...(refused.includes('before') && { before: undefined })
	};
	if (kept.person !== query.person || kept.before !== query.before) {
		redirect(303, auditHref(event.url.pathname, kept));
	}
	failLoad(event, audit);
};
