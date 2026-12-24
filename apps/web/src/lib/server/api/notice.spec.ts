import { isActionFailure } from '@sveltejs/kit';
import { describe, expect, it } from 'vitest';
import { UNAVAILABLE_MESSAGE } from '#lib/config/messages.js';
import { idFrom, notice } from './notice.js';

const event = { url: new URL('https://app.exemplo/t/atelie-lume/membros?/remover') };

const refuse = (status: number, error?: object) => {
	const result = notice(event, { response: new Response(null, { status }), error }, 'pessoas', '');
	if (!isActionFailure(result)) return expect.unreachable();
	return { status: result.status, data: result.data as unknown };
};

describe('notice', () => {
	it('confirma no lugar certo da página', () => {
		const result = { response: new Response(null, { status: 204 }) };
		expect(notice(event, result, 'pessoas', 'Pessoa removida')).toEqual({
			place: 'pessoas',
			notice: { kind: 'success', text: 'Pessoa removida' }
		});
	});

	it('explica a recusa', () => {
		const text = 'Você é o único Dono. Torne outra pessoa Dono antes de sair.';
		expect(refuse(409, { type: 'last-owner' })).toEqual({
			status: 409,
			data: { place: 'pessoas', notice: { kind: 'error', text } }
		});
	});

	// Não há campo na tela para receber o erro, então ele vira a mensagem.
	it('um erro de campo não se perde', () => {
		const message = 'Esta pessoa já participa da empresa.';
		const errors = [{ field: 'email', code: 'already_member', message }];
		expect(refuse(422, { type: 'validation', errors })).toMatchObject({
			data: { notice: { text: message } }
		});
	});

	it('sem detalhes, diz para tentar de novo', () => {
		expect(refuse(500)).toMatchObject({ data: { notice: { text: UNAVAILABLE_MESSAGE } } });
	});
});

describe('idFrom', () => {
	const read = (id?: string) => {
		const data = new FormData();
		if (id !== undefined) data.set('id', id);
		return idFrom(data);
	};

	it('só aceita um identificador, porque ele vira parte do endereço da API', () => {
		const id = '01a29fd5-236a-75ed-9575-d0b687496ed2';
		expect(read(id)).toBe(id);
		for (const other of [undefined, '', '..', `${id}/resend`, id.slice(1)]) {
			expect(read(other)).toBeUndefined();
		}
	});
});
