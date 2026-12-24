import { describe, expect, it } from 'vitest';
import { inviteSchema } from './invitation.js';

const issues = (input: unknown) => {
	const { error } = inviteSchema.safeParse(input);
	return error?.issues.map(({ path, message }) => [path[0], message]) ?? [];
};

describe('inviteSchema', () => {
	it('tira os espaços do e-mail e usa Leitura quando nada foi escolhido', () => {
		expect(inviteSchema.parse({ email: ' bia@exemplo.com ' })).toEqual({
			email: 'bia@exemplo.com',
			role: 'viewer'
		});
	});

	it('explica o que corrigir em cada campo', () => {
		expect(issues({ email: '', role: 'sales' })).toContainEqual(['email', 'Informe o e-mail.']);
		expect(issues({ email: 'bia', role: 'sales' })).toEqual([
			['email', 'Informe um e-mail válido.']
		]);
		expect(issues({ email: 'bia@exemplo.com', role: 'chefe' })).toEqual([
			['role', 'Escolha uma das funções.']
		]);
	});
});
