/**
 * Pedidos que nascem da digitação. Espera uma pausa, cancela o pedido anterior e só entrega a
 * resposta do último: uma antiga que chega tarde nunca substitui a nova.
 */
export function latest<A, R>(
	run: (input: A, signal: AbortSignal) => Promise<R>,
	deliver: (result: R, input: A) => void,
	waitMs: number
) {
	let timer: ReturnType<typeof setTimeout> | undefined;
	let current: AbortController | undefined;

	function cancel(): void {
		clearTimeout(timer);
		current?.abort();
		current = undefined;
	}

	async function start(input: A): Promise<void> {
		const mine = new AbortController();
		current = mine;
		try {
			const result = await run(input, mine.signal);
			if (!mine.signal.aborted) deliver(result, input);
		} catch (cause) {
			if (!mine.signal.aborted) throw cause;
		}
	}

	return {
		ask(input: A): void {
			cancel();
			timer = setTimeout(() => void start(input), waitMs);
		},
		cancel
	};
}
