/**
 * O que foi digitado e ainda não foi salvo, guardado só nesta aba: sobrevive a recarregar e a
 * entrar de novo, e some quando a aba fecha. Cada cópia tem dono, porque outra pessoa pode entrar
 * na mesma aba. Nunca guarda nada de sessão.
 */
const PREFIX = 'rascunho:';

/** Entre sair da conta e a página fechar, uma gravação atrasada traria a cópia de volta. */
let leaving = false;

/** O navegador pode proibir ou estar cheio. A tela continua funcionando, só sem a cópia. */
function attempt<T>(action: () => T): T | undefined {
	try {
		return action();
	} catch {
		return undefined;
	}
}

export interface TabDraft<T> {
	read(): T | undefined;
	write(value: T): void;
	clear(): void;
}

export function tabDraft<T>(key: string, owner: string): TabDraft<T> {
	const name = PREFIX + key;
	const clear = () => void attempt(() => sessionStorage.removeItem(name));
	return {
		read() {
			const saved = attempt(
				() => JSON.parse(sessionStorage.getItem(name) ?? 'null') as { owner?: string; value?: T }
			);
			if (saved?.owner === owner) return saved.value;
			clear();
			return undefined;
		},
		write(value) {
			if (leaving) return;
			attempt(() => sessionStorage.setItem(name, JSON.stringify({ owner, value })));
		},
		clear
	};
}

/** Ao sair da conta. */
export function clearTabDrafts(): void {
	attempt(() => {
		const names = Array.from({ length: sessionStorage.length }, (_, index) =>
			sessionStorage.key(index)
		);
		for (const name of names) if (name?.startsWith(PREFIX)) sessionStorage.removeItem(name);
		// Quem desiste de sair, na pergunta do navegador, continua na página e volta a digitar.
		window.addEventListener('input', () => (leaving = false), { once: true, capture: true });
		leaving = true;
	});
}
