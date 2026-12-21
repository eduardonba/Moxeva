# ADR-0002 — SvelteKit 3

- **Status:** aceita (2026-12-20)

## Contexto
Em 2026-12-20 a versão atual é `@sveltejs/kit` 3.5.3 (Vite 8, Svelte ≥ 5.57.1, vite-plugin-svelte 7). A linha 2.x (2.70.4) está em manutenção.

## Decisão
Usar SvelteKit 3 com Svelte 5 (runes), Vite 8 e `@sveltejs/adapter-node` 6.

## Consequências
- (+) Linha com suporte ativo pelos próximos anos.
- (−) Major recente: bibliotecas podem demorar a acompanhar. Peers verificados: Superforms 3.1 (`kit ^2.12 || ^3`), shadcn-svelte/bits-ui, LayerChart 2.17, TanStack Query 6.
- Versões exatas no lockfile e Dependabot agrupado.
