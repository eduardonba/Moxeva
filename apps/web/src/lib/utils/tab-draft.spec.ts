import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { clearTabDrafts, tabDraft } from './tab-draft.js';

class FakeStorage {
	entries = new Map<string, string>();
	get length() {
		return this.entries.size;
	}
	key = (index: number) => [...this.entries.keys()][index] ?? null;
	getItem = (key: string) => this.entries.get(key) ?? null;
	setItem = (key: string, value: string) => void this.entries.set(key, value);
	removeItem = (key: string) => void this.entries.delete(key);
}

let storage: FakeStorage;
beforeEach(() => {
	storage = new FakeStorage();
	vi.stubGlobal('sessionStorage', storage);
});
afterEach(() => void vi.unstubAllGlobals());

const KEY = 'orcamento:1';

describe('tabDraft', () => {
	it('devolve o que a mesma pessoa guardou', () => {
		tabDraft(KEY, 'ana@exemplo.com').write({ title: 'Reforma' });
		expect(tabDraft(KEY, 'ana@exemplo.com').read()).toEqual({ title: 'Reforma' });
		expect(tabDraft('orcamento:2', 'ana@exemplo.com').read()).toBeUndefined();
	});

	it('não devolve a outra pessoa, e apaga', () => {
		tabDraft(KEY, 'ana@exemplo.com').write({ title: 'Reforma' });
		expect(tabDraft(KEY, 'bia@exemplo.com').read()).toBeUndefined();
		expect(storage.length).toBe(0);
	});

	it.each(['{', 'null', '"texto"', '[]', '{"value":1}'])('ignora conteúdo estragado: %s', (raw) => {
		tabDraft(KEY, 'ana@exemplo.com').write('x');
		storage.setItem(storage.key(0), raw);
		expect(tabDraft(KEY, 'ana@exemplo.com').read()).toBeUndefined();
	});

	it('limpar apaga só esta cópia', () => {
		const first = tabDraft(KEY, 'ana@exemplo.com');
		const second = tabDraft('orcamento:2', 'ana@exemplo.com');
		first.write(1);
		second.write(2);
		first.clear();
		expect(first.read()).toBeUndefined();
		expect(second.read()).toBe(2);
	});

	it('clearTabDrafts apaga todas as cópias, e nada além delas', () => {
		storage.setItem('outra-coisa', 'fica');
		tabDraft(KEY, 'ana@exemplo.com').write(1);
		tabDraft('orcamento:2', 'bia@exemplo.com').write(2);
		clearTabDrafts();
		expect([...storage.entries.keys()]).toEqual(['outra-coisa']);
	});

	it('navegador cheio ou que proíbe guardar não quebra a tela', () => {
		const refuse = () => {
			throw new DOMException('cheio', 'QuotaExceededError');
		};
		Object.assign(storage, { setItem: refuse, getItem: refuse, removeItem: refuse, key: refuse });
		const draft = tabDraft(KEY, 'ana@exemplo.com');
		expect(() => draft.write(1)).not.toThrow();
		expect(draft.read()).toBeUndefined();
		expect(() => draft.clear()).not.toThrow();
		expect(() => clearTabDrafts()).not.toThrow();
	});
});
