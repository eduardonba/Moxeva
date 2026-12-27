import { describe, expect, it } from 'vitest';
import type { components } from '#lib/api/schema.js';
import {
	describeAnswer,
	describeApproval,
	describeProposalEvent,
	toProposalForm
} from './proposal.js';
import { answer, proposal } from './proposal.fixture.js';

type Kind = components['schemas']['ProposalEventKind'];

const event = (type: Kind, by: string | null = 'Ana Lima') => ({
	type,
	by,
	at: '2026-12-25T17:30:00Z'
});
const byCompany = answer({ by_client: false, name: 'Ana Lima' });

describe('describeApproval', () => {
	it.each([
		[answer(), 'Este é o conteúdo que o cliente aprovou em 25/12/2026.'],
		[
			answer({ by_client: false, name: null }),
			'Este é o conteúdo que alguém que saiu registrou como aprovado em 25/12/2026.'
		]
	])('%#', (given, text) => expect(describeApproval(given)).toBe(text));
});

describe('describeProposalEvent', () => {
	it.each([
		['sent', 'Ana Lima enviou a proposta.'],
		['link_replaced', 'Ana Lima trocou o link.'],
		['canceled', 'Ana Lima cancelou a proposta.'],
		['superseded', 'Ana Lima enviou uma versão nova no lugar desta.'],
		['approved', 'Ana Lima registrou a aprovação.'],
		['rejected', 'Ana Lima registrou a recusa.']
	] as const)('%s, por alguém da empresa', (type, text) => {
		expect(describeProposalEvent(event(type), byCompany)).toBe(text);
	});

	it.each([
		['viewed', 'O cliente abriu a proposta pela primeira vez.'],
		['expired', 'A proposta venceu.'],
		['approved', 'Aprovada pelo link por Maria Souza.'],
		['rejected', 'Recusada pelo link por Maria Souza.']
	] as const)('%s, sem ninguém da empresa', (type, text) => {
		expect(describeProposalEvent(event(type, null), answer())).toBe(text);
	});

	// Quem saiu não pode fazer uma resposta da empresa parecer do cliente.
	it.each(['sent', 'approved'] as const)('%s, por alguém que saiu', (type) => {
		const text = describeProposalEvent(event(type, null), { ...byCompany, name: null });
		expect(text).toMatch(/^Alguém que saiu /);
	});
});

describe('describeAnswer', () => {
	it('do cliente', () => {
		expect(describeAnswer(answer())).toBe(
			'Aprovada pelo link por Maria Souza em 25/12/2026 14:30.'
		);
		expect(describeAnswer(answer({ decision: 'rejected' }))).toMatch(/^Recusada pelo link por/);
	});

	it('registrada pela empresa, nunca como do cliente', () => {
		expect(describeAnswer(byCompany)).toBe(
			'Resposta registrada por Ana Lima em 25/12/2026 14:30. O cliente não respondeu pelo link.'
		);
		expect(describeAnswer({ ...byCompany, name: null })).toMatch(
			/^Resposta registrada por alguém que saiu em /
		);
	});
});

it('proposta nos campos da tela', () => {
	expect(toProposalForm(proposal({ terms: 'Sinal de 50%', valid_until: null }))).toEqual({
		title: 'Reforma da loja',
		intro: '',
		terms: 'Sinal de 50%',
		valid_until: '',
		revision: 2
	});
});
