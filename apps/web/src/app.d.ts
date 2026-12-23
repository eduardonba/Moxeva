// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
import type { SessionState } from '#lib/server/auth/session.js';

declare global {
	namespace App {
		// interface Error {}
		interface Locals {
			/** Definida em hooks.server.ts para toda requisição. */
			session: SessionState;
		}
		// interface PageData {}
		// interface PageState {}
		// interface Platform {}
	}
}

export {};
