import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { answerApi } from '../../../test/api.js';
import { countView } from './count-view.js';

let requests: ReturnType<typeof answerApi>;
let stop: (() => void) | undefined;

/** Muda o que o navegador diz da página e avisa, como ele faria. */
function become(changes: { visibilityState?: string; prerendering?: boolean }) {
	for (const [name, value] of Object.entries(changes)) {
		Object.defineProperty(document, name, { value, configurable: true });
	}
	document.dispatchEvent(new Event('visibilitychange'));
	document.dispatchEvent(new Event('prerenderingchange'));
}

beforeEach(() => {
	requests = answerApi(() => new Response(null, { status: 204 }));
});
afterEach(() => {
	stop?.();
	vi.restoreAllMocks();
	Reflect.deleteProperty(document, 'visibilityState');
	Reflect.deleteProperty(document, 'prerendering');
});

describe('countView', () => {
	it('visível, conta uma vez, mesmo que a pessoa saia e volte', () => {
		stop = countView('segredo');
		become({ visibilityState: 'hidden' });
		become({ visibilityState: 'visible' });
		expect(requests).toHaveLength(1);
	});

	it.each([
		['escondida', { visibilityState: 'hidden' }, { visibilityState: 'visible' }],
		['pré-carregada', { prerendering: true }, { prerendering: false }]
	])('%s, só conta quando aparece', (_, before, after) => {
		become(before);
		stop = countView('segredo');
		expect(requests).toHaveLength(0);
		become(after);
		expect(requests).toHaveLength(1);
	});

	it('fechada antes de aparecer, não conta', () => {
		become({ visibilityState: 'hidden' });
		countView('segredo')();
		become({ visibilityState: 'visible' });
		expect(requests).toHaveLength(0);
	});
});
