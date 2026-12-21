/** Identidade do produto (ADR-0015). "Moxeva" é a marca; "Gestão comercial", a descrição. */
export const BRAND = { name: 'Moxeva', tagline: 'Gestão comercial' } as const;

/** Título da aba: "Moxeva — Gestão comercial" ou "<página> — Moxeva". */
export function pageTitle(title?: string): string {
	return title ? `${title} — ${BRAND.name}` : `${BRAND.name} — ${BRAND.tagline}`;
}
