import { describe, expect, it } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import SuspendedNotice from './SuspendedNotice.svelte';
import type { SuspensionReason } from './suspension.js';

const LIMITS =
	'Vocês continuam lendo e baixando tudo, mas não podem mudar nada, e os links de propostas não abrem.';
const REST = `${LIMITS} Para resolver, fale com a equipe do Moxeva.`;

describe('SuspendedNotice', () => {
	it.each<[SuspensionReason | null, string]>([
		['abuse', `Motivo: uso indevido. ${REST}`],
		['security', `Motivo: segurança. ${REST}`],
		['other', `Motivo: outro motivo. ${REST}`],
		// Pedido judicial: a API não conta à empresa.
		[null, `${LIMITS} Para saber o motivo, fale com a equipe do Moxeva.`],
		// Se um dia contar, a tela também não mostra.
		['court_order', `${LIMITS} Para saber o motivo, fale com a equipe do Moxeva.`]
	])('motivo %s', async (reason, text) => {
		// Já é dia 12 em Londres, e ainda dia 11 em São Paulo.
		await render(SuspendedNotice, { suspension: { since: '2027-01-12T01:30:00Z', reason } });
		const notice = page.getByRole('note', { name: 'Empresa suspensa' });
		await expect
			.element(notice)
			.toHaveTextContent(`Esta empresa está suspensa desde 11/01/2027. ${text}`);
	});
});
