import { describe, expect, it } from 'vitest';
import type { components } from '#lib/api/schema.js';
import { entryWith } from './platform.fixture.js';
import { describeAction, type PlatformAuditEntry } from './platform.js';

type Action = components['schemas']['PlatformAction'];

const PHRASES: Record<Action, [Partial<PlatformAuditEntry>, string][]> = {
	'platform.admin_granted': [
		[{ person: 'Bia' }, 'deu o acesso de administração a Bia'],
		[{}, 'deu o acesso de administração a uma conta excluída']
	],
	'platform.admin_revoked': [[{ person: 'Bia' }, 'tirou o acesso de administração de Bia']],
	'platform.login': [[{}, 'entrou na administração']],
	'platform.login_failed': [[{}, 'errou a senha da administração']],
	'platform.tenant_viewed': [[{}, 'abriu a página da empresa']],
	'platform.plan_changed': [
		[{ plan_change: { from: 'Grátis', to: 'Equipe' } }, 'mudou o plano de Grátis para Equipe'],
		[{}, 'mudou o plano']
	],
	'platform.tenant_suspended': [
		[{ reason: 'court_order' }, 'suspendeu a empresa (pedido judicial)'],
		[
			{ previous_reason: 'other', reason: 'abuse' },
			'mudou o motivo da suspensão de outro motivo para uso indevido'
		],
		[{}, 'suspendeu a empresa']
	],
	'platform.tenant_reactivated': [[{}, 'reativou a empresa']]
};

describe('describeAction', () => {
	it('toda ação tem frase, com e sem os detalhes', () => {
		for (const [action, cases] of Object.entries(PHRASES)) {
			for (const [more, phrase] of cases) {
				expect(describeAction(entryWith({ action: action as Action, ...more }))).toBe(phrase);
			}
		}
	});

	it('uma ação de uma versão mais nova não quebra a lista', () => {
		expect(describeAction(entryWith({ action: null }))).toBe(
			'fez algo que esta versão não conhece'
		);
	});
});
