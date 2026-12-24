import type { ActionResult, SubmitFunction } from '$app/forms';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Harness from './ActionFormHarness.test.svelte';

// O enhance de verdade só aplica uma resposta com o app iniciado, o que não acontece aqui. Este faz
// a parte dele: chama a função de envio e entrega o resultado. O verdadeiro é usado em
// action-form.svelte.spec.ts e nos testes de ponta a ponta.
const kit = vi.hoisted(() => ({
	result: {} as ActionResult,
	update: vi.fn(() => Promise.resolve())
}));
vi.mock('$app/forms', () => ({
	enhance: (form: HTMLFormElement, submit: SubmitFunction) => {
		const send = async (event: SubmitEvent) => {
			const input = { cancel: () => undefined, submitter: event.submitter };
			const done = await submit(input as Parameters<SubmitFunction>[0]);
			const output = { result: kit.result, update: kit.update };
			await done?.(output as unknown as Parameters<NonNullable<typeof done>>[0]);
		};
		const listener = (event: SubmitEvent) => {
			event.preventDefault();
			void send(event);
		};
		form.addEventListener('submit', listener);
		return { destroy: () => form.removeEventListener('submit', listener) };
	}
}));

const save = () => page.getByRole('button', { name: 'Salvar' });
const role = () => page.getByRole('combobox', { name: 'Função' });

const send = async (result: ActionResult) => {
	kit.result = result;
	const onresult = vi.fn<(result: ActionResult) => void>();
	await render(Harness, { onresult });
	await role().selectOptions('Leitura');
	await save().click();
	await vi.waitFor(() => expect(onresult).toHaveBeenCalledExactlyOnceWith(result));
};

beforeEach(() => {
	vi.clearAllMocks();
	// A resposta de verdade demora: o botão desabilitado já perdeu o foco quando ela chega.
	kit.update.mockImplementation(() =>
		vi.waitFor(() => expect(document.activeElement).toBe(document.body))
	);
});

describe('ActionForm, depois da resposta', () => {
	// Uma recusa costuma querer dizer que a tela está velha.
	it.each(['failure', 'success'] as const)(
		'%s: atualiza a página, mantém a escolha e devolve o foco',
		async (type) => {
			await send({ type, status: 200, data: {}, location: '/' });
			expect(kit.update).toHaveBeenCalledExactlyOnceWith({ reset: false, refreshAll: true });
			await expect.element(role()).toHaveValue('viewer');
			await expect.element(save()).toBeEnabled();
			await expect.element(save()).toHaveFocus();
		}
	);

	// O motivo de uma recusa aparece no alto da lista, e a tela não pode voltar para o botão.
	it('devolver o foco não rola a página', async () => {
		document.body.style.paddingTop = '3000px';
		const lostFocus = kit.update.getMockImplementation()!;
		kit.update.mockImplementation(async () => {
			await lostFocus();
			window.scrollTo(0, 0);
		});
		await send({ type: 'failure', status: 429, data: {}, location: '/' });
		await expect.element(save()).toHaveFocus();
		expect(window.scrollY).toBe(0);
		document.body.style.paddingTop = '';
	});

	// A página de erro já vai aparecer: carregar os dados de novo só atrasaria.
	it('com erro, não atualiza a página', async () => {
		await send({ type: 'error', error: { message: 'Falha' } } as ActionResult);
		expect(kit.update).toHaveBeenCalledExactlyOnceWith({ reset: false, refreshAll: false });
	});
});
