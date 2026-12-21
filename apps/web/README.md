# apps/web

Frontend SvelteKit 3 (Svelte 5, TypeScript 6, Tailwind CSS 4). Atua como BFF: toda regra de negócio fica na API Rust (ver [ADR-0001](../../docs/decisions/0001-monolito-modular-com-bff.md)).

## Comandos

```bash
pnpm dev          # servidor de desenvolvimento
pnpm check        # svelte-check (tipos)
pnpm lint         # prettier + eslint
pnpm test:unit    # Vitest (unidade + componentes no navegador)
pnpm test:e2e     # Playwright
pnpm build        # build de produção (adapter-node)
```
