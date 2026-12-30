import { describe, expect, it } from 'vitest';
import { auditHref, readAuditQuery, type AuditQuery } from './audit-query.js';
import { ENTRY_ID, TARGET_ID } from './audit.fixture.js';

const read = (search: string) => readAuditQuery(new URL(`https://app.exemplo/auditoria${search}`));

describe('filtros da auditoria no endereço', () => {
	it('ida e volta', () => {
		const query: AuditQuery = {
			person: ENTRY_ID,
			subject: 'team',
			from: '2027-01-01',
			to: '2027-01-31',
			before: TARGET_ID
		};
		const href = auditHref('/auditoria', query);
		expect(href).toBe(
			`/auditoria?pessoa=${ENTRY_ID}&assunto=team&de=2027-01-01&ate=2027-01-31&antes=${TARGET_ID}`
		);
		expect(read(href.replace('/auditoria', ''))).toEqual(query);
		expect(auditHref('/auditoria', {})).toBe('/auditoria');
	});

	it('o que não vale é ignorado', () => {
		const nothing = {
			person: undefined,
			subject: undefined,
			from: undefined,
			to: undefined,
			before: undefined
		};
		for (const search of [
			'',
			'?pessoa=&assunto=&de=&ate=&antes=',
			'?pessoa=ana&assunto=senhas&de=2027-02-30&ate=ontem&antes=1',
			`?pessoa=${ENTRY_ID}x&de=0202-01-01&ate=2027-1-1`,
			'?de=3000-01-01&ate=2027-13-01'
		]) {
			expect(read(search)).toEqual(nothing);
		}
		expect(read('?de=2028-02-29').from).toBe('2028-02-29');
	});
});
