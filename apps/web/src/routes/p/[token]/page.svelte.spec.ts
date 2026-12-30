import { beforeEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import {
	proposalDocument,
	publicAnswer,
	publicProposal
} from '#lib/features/proposals/proposal.fixture.js';
import type { PublicProposal } from '#lib/features/proposals/client.js';
import { answerApi } from '../../../test/api.js';
import ErrorPage from './+error.svelte';
import Page from './+page.svelte';

const TOKEN = 'segredo';
const state = vi.hoisted(() => ({
	page: { status: 200, url: new URL('https://app.exemplo/p/segredo'), error: { message: '' } }
}));
vi.mock('$app/state', () => state);

let requests: ReturnType<typeof answerApi>;
beforeEach(() => {
	vi.restoreAllMocks();
	requests = answerApi(() => new Response(null, { status: 204 }));
	state.page.url = new URL('https://app.exemplo/p/segredo');
	document.head
		.querySelectorAll('meta[property], meta[name=robots]')
		.forEach((tag) => tag.remove());
});

const show = (
	changes: Partial<PublicProposal> = {},
	{ asking, result = null }: { asking?: string; result?: object | null } = {}
) => {
	if (asking) state.page.url = new URL(`https://app.exemplo/p/segredo?resposta=${asking}`);
	return render(Page, {
		data: { proposal: publicProposal(changes) },
		params: { token: TOKEN },
		form: result as never
	});
};
const link = (name: string) => page.getByRole('link', { name, exact: true });
const button = (name: string) => page.getByRole('button', { name, exact: true });
const field = (name: string) => page.getByRole('textbox', { name, exact: true });
const noAnswer = () => {
	for (const name of ['Aprovar', 'Recusar']) expect(link(name).query()).toBeNull();
	expect(page.getByRole('button').query()).toBeNull();
};

describe('enviada', () => {
	it('mostra a folha, até quando vale e como responder', async () => {
		await show();
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Reforma da loja');
		await expect
			.element(page.getByText('Vale até 31/01/2027, às 23h59 (horário de São Paulo).'))
			.toBeVisible();
		await expect.element(link('Aprovar')).toHaveAttribute('href', '/p/segredo?resposta=aprovar');
		await expect.element(link('Recusar')).toHaveAttribute('href', '/p/segredo?resposta=recusar');
	});

	it('conta a visita uma vez, com o token no corpo', async () => {
		await show();
		await vi.waitFor(() => expect(requests).toHaveLength(1));
		expect(requests[0]).toEqual({
			method: 'POST',
			url: '/api/v1/public/proposals/viewed',
			body: { token: TOKEN }
		});
	});

	it('aprovar: o que a pessoa lê antes de confirmar', async () => {
		await show({}, { asking: 'aprovar' });
		await expect
			.element(page.getByRole('heading', { name: 'Aprovar a proposta 12' }))
			.toBeVisible();
		await expect
			.element(
				page.getByText(
					'Este é um aceite comercial. Registramos seu nome, a data e o conteúdo aprovado. Não é uma assinatura digital certificada.'
				)
			)
			.toBeVisible();
		await expect.element(page.getByText('A resposta é definitiva.')).toBeVisible();
		await expect.element(field('Seu nome')).toHaveFocus();
		expect(field('Motivo (opcional)').query()).toBeNull();
		expect(button('Confirmar aprovação').element().closest('form')!.getAttribute('action')).toBe(
			'?/aprovar&resposta=aprovar'
		);
		await expect.element(link('Voltar')).toHaveAttribute('href', '/p/segredo');
	});

	it('recusar: pede o motivo, sem obrigar', async () => {
		await show({}, { asking: 'recusar' });
		await expect
			.element(page.getByRole('heading', { name: 'Recusar a proposta 12' }))
			.toBeVisible();
		await expect
			.element(page.getByText('A resposta é definitiva. A empresa recebe seu nome e o motivo.'))
			.toBeVisible();
		await expect.element(field('Motivo (opcional)')).toBeVisible();
		expect(button('Confirmar recusa').element().closest('form')!.getAttribute('action')).toBe(
			'?/recusar&resposta=recusar'
		);
	});

	it('o erro fica no campo, com o resto do que foi digitado', async () => {
		await show(
			{},
			{
				asking: 'recusar',
				result: { name: '', note: 'Achei caro', errors: { name: 'Informe seu nome.' } }
			}
		);
		await expect.element(field('Seu nome')).toHaveAccessibleDescription(/Informe seu nome\./);
		await expect.element(field('Motivo (opcional)')).toHaveValue('Achei caro');
		const form = button('Confirmar recusa').element().closest('form')!;
		expect(new FormData(form).has('retry')).toBe(false);
	});

	it('sem JavaScript, o envio sem retorno também é lembrado', async () => {
		const result = { name: 'Maria Souza', note: '', unconfirmed: true as const };
		await show({}, { asking: 'aprovar', result });
		const form = button('Confirmar aprovação').element().closest('form')!;
		expect(new FormData(form).get('retry')).toBe('1');
	});

	const lost = { type: 'error', error: { message: '' }, status: 500 };
	/** A action, quando a API não responde. Aqui sem os dados: só o aplicativo sabe decodificá-los. */
	const down = { type: 'failure', status: 503 };
	it.each([
		['a conexão caiu', lost],
		['a API está fora do ar', down]
	])(
		'%s: diz que não sabe e mantém o digitado; o clique duplo envia uma vez',
		async (_, outcome) => {
			await show({}, { asking: 'aprovar' });
			// O corte da conexão em si é conferido de ponta a ponta: aqui falta o aplicativo em volta.
			const { promise: reply, resolve: release } = Promise.withResolvers<Response>();
			const send = vi.spyOn(window, 'fetch').mockReturnValue(reply);
			await field('Seu nome').fill('Maria Souza');
			await button('Confirmar aprovação').dblClick();
			release(Response.json(outcome, { status: outcome.status }));
			await expect
				.element(page.getByRole('alert'))
				.toHaveTextContent(
					'Não foi possível confirmar se a resposta chegou. Toque de novo: ela só vale uma vez.'
				);
			// A visita também é um pedido, e não entra na conta.
			const answers = send.mock.calls.filter(([url]) => (url as URL).href?.includes('?/aprovar'));
			expect(answers).toHaveLength(1);
			await expect.element(field('Seu nome')).toHaveValue('Maria Souza');
			await expect.element(button('Confirmar aprovação')).toBeEnabled();
			// O próximo envio conta que houve um sem retorno.
			const form = button('Confirmar aprovação').element().closest('form')!;
			expect(new FormData(form).get('retry')).toBe('1');
		}
	);
});

describe('sem o que responder', () => {
	it.each([
		[publicAnswer(), 'Proposta aprovada por Maria Souza em 25/12/2026 14:30.'],
		[
			publicAnswer({ decision: 'rejected' }),
			'Proposta recusada por Maria Souza em 25/12/2026 14:30.'
		],
		[
			publicAnswer({ by_client: false, name: 'Ateliê Lume' }),
			'Ateliê Lume registrou esta proposta como aprovada em 25/12/2026 14:30.'
		],
		[
			publicAnswer({ by_client: false, name: 'Ateliê Lume', decision: 'rejected' }),
			'Ateliê Lume registrou esta proposta como recusada em 25/12/2026 14:30.'
		]
	])('respondida %#', async (answer, text) => {
		// Mesmo que o endereço ainda peça a resposta.
		await show({ state: answer.decision, answer }, { asking: 'aprovar' });
		await expect.element(page.getByText(text)).toBeVisible();
		await expect.element(page.getByRole('heading', { level: 1 })).toBeVisible();
		expect(page.getByText(/Vale até/).query()).toBeNull();
		noAnswer();
		expect(requests).toEqual([]);
	});

	it('vencida: só a empresa, o número e a data', async () => {
		await show({ state: 'expired', document: null });
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Proposta 12 de Ateliê Lume');
		await expect.element(page.getByText('Esta proposta venceu em 31/01/2027.')).toBeVisible();
		await expect.element(page.getByText('Peça uma nova para Ateliê Lume.')).toBeVisible();
		noAnswer();
		expect(requests).toEqual([]);
	});

	it('venceu antes de a resposta chegar: diz que nada foi registrado', async () => {
		await show(
			{ state: 'expired', document: null },
			{ asking: 'aprovar', result: { name: 'Maria', note: '', late: true } }
		);
		await expect
			.element(page.getByText('O prazo acabou antes da sua resposta. Nada foi registrado.'))
			.toBeVisible();
		noAnswer();
	});

	it('alguém da empresa: aviso, sem botões, e a visita não conta', async () => {
		await show({ viewing_as_member: true }, { asking: 'aprovar' });
		await expect
			.element(
				page.getByText(
					'Você está vendo como o cliente. Sua visita não conta, e a resposta só pode ser dada por ele.'
				)
			)
			.toBeVisible();
		noAnswer();
		expect(requests).toEqual([]);
	});
});

describe('PDF e logo', () => {
	const logo = () => page.getByRole('img', { name: 'Ateliê Lume' });

	it.each([
		{},
		{ state: 'approved' as const, answer: publicAnswer() },
		{ state: 'rejected' as const, answer: publicAnswer({ decision: 'rejected' }) },
		{ viewing_as_member: true }
	])('oferece o PDF: %o', async (changes) => {
		await show(changes);
		await expect.element(link('Baixar PDF')).toHaveAttribute('href', '/p/segredo/pdf');
		// Sem isto, uma recusa baixaria um arquivo quebrado no lugar de abrir a página de erro.
		await expect.element(link('Baixar PDF')).not.toHaveAttribute('download');
		expect(logo().query()).toBeNull();
	});

	it('fica longe de Aprovar e Recusar, antes do documento', async () => {
		await show();
		const follows = (a: Element, b: Element) =>
			Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
		const sheet = page.getByRole('article').element();
		expect(follows(link('Baixar PDF').element(), sheet)).toBe(true);
		expect(follows(sheet, link('Aprovar').element())).toBe(true);
	});

	it('mostra a logo quando há uma', async () => {
		await show({ logo: true });
		await expect.element(logo()).toHaveAttribute('src', '/p/segredo/logo');
	});

	it('o link vencido não oferece o PDF nem pede a logo', async () => {
		await show({ state: 'expired', document: null, logo: false });
		await expect.element(page.getByText('Esta proposta venceu em 31/01/2027.')).toBeVisible();
		expect(link('Baixar PDF').query()).toBeNull();
		expect(page.getByRole('img').query()).toBeNull();
	});
});

describe('prévia do link', () => {
	it('só diz o nome da empresa', async () => {
		await show();
		expect(document.title).toBe('Proposta de Ateliê Lume');
		const meta = [...document.head.querySelectorAll('meta[property], meta[name=robots]')].map(
			(tag) => [
				tag.getAttribute('property') ?? tag.getAttribute('name'),
				tag.getAttribute('content')
			]
		);
		expect(meta).toEqual([
			['robots', 'noindex, nofollow'],
			['og:title', 'Proposta de Ateliê Lume'],
			['og:description', 'Abra para ver a proposta.']
		]);
	});
});

describe('celular', () => {
	it('os botões ficam ao alcance no alto do documento e não cobrem o fim dele', async () => {
		await page.viewport(375, 700);
		const items = Array.from({ length: 40 }, (_, position) => ({
			...proposalDocument().items[0],
			name: `Item ${position}`
		}));
		const { container } = await show({
			document: proposalDocument({ items, terms: 'Fim do documento' })
		});
		window.scrollTo(0, 0);
		const bottom = () => link('Aprovar').element().getBoundingClientRect().bottom;
		expect(bottom()).toBeLessThanOrEqual(700);
		window.scrollTo(0, document.documentElement.scrollHeight);
		await expect
			.poll(() => page.getByText('Fim do documento').element().getBoundingClientRect().bottom)
			.toBeLessThan(link('Aprovar').element().getBoundingClientRect().top);
		expect(container.scrollWidth).toBeLessThanOrEqual(375);
	});
});

describe('página de erro', () => {
	const failWith = (status: number, message: string) => {
		Object.assign(state.page, { status, error: { message } });
		return render(ErrorPage);
	};

	it.each([
		'Peça um novo para quem enviou a proposta.',
		'Sua resposta não foi registrada. Peça um link novo para quem enviou a proposta.'
	])('link que não vale: %s', async (message) => {
		await failWith(404, message);
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('Este link não vale mais');
		await expect.element(page.getByText(message)).toBeVisible();
		expect(link('Tentar de novo').query()).toBeNull();
	});

	it.each([429, 503])('%i oferece tentar de novo no mesmo endereço', async (status) => {
		await failWith(status, 'Tente de novo em alguns instantes.');
		await expect.element(link('Tentar de novo')).toHaveAttribute('href', '/p/segredo');
		await expect
			.element(page.getByRole('heading', { level: 1 }))
			.toHaveTextContent('A proposta não abriu');
	});
});
