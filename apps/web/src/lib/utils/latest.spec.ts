import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { latest } from './latest.js';

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

function setup() {
	const pending: { text: string; signal: AbortSignal; answer: (result: string) => void }[] = [];
	const run = vi.fn(
		(text: string, signal: AbortSignal) =>
			new Promise<string>((resolve) => pending.push({ text, signal, answer: resolve }))
	);
	const deliver = vi.fn();
	return { pending, run, deliver, search: latest(run, deliver, 300) };
}

describe('latest', () => {
	it('cinco teclas em 200 ms viram um pedido, com o último texto', async () => {
		const { run, search } = setup();
		for (const text of ['m', 'ma', 'mar', 'mari', 'maria']) {
			search.ask(text);
			await vi.advanceTimersByTimeAsync(40);
		}
		expect(run).not.toHaveBeenCalled();
		await vi.advanceTimersByTimeAsync(300);
		expect(run).toHaveBeenCalledOnce();
		expect(run.mock.calls[0][0]).toBe('maria');
	});

	it('o pedido antigo é cancelado, e a resposta dele não aparece nem se chegar depois', async () => {
		const { pending, search, deliver } = setup();
		search.ask('ana');
		await vi.advanceTimersByTimeAsync(300);
		search.ask('bia');
		expect(pending[0].signal.aborted).toBe(true);
		await vi.advanceTimersByTimeAsync(300);
		pending[1].answer('resposta de bia');
		pending[0].answer('resposta de ana');
		await vi.runAllTimersAsync();
		expect(deliver.mock.calls).toEqual([['resposta de bia', 'bia']]);
	});

	it('cancelar esquece o que estava esperando e o que estava no ar, sem erro', async () => {
		const run = vi.fn((_: string, signal: AbortSignal) => {
			return new Promise<string>((_, reject) =>
				signal.addEventListener('abort', () => reject(signal.reason as Error))
			);
		});
		const deliver = vi.fn();
		const search = latest(run, deliver, 300);
		search.ask('ana');
		search.cancel();
		await vi.advanceTimersByTimeAsync(300);
		expect(run).not.toHaveBeenCalled();

		search.ask('bia');
		await vi.advanceTimersByTimeAsync(300);
		search.cancel();
		await vi.runAllTimersAsync();
		expect(deliver).not.toHaveBeenCalled();
	});
});
