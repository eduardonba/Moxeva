# ADR-0003 — TypeScript 6.0 e geração de tipos a partir do OpenAPI

- **Status:** aceita (2026-12-20)

## Contexto
O TypeScript 7.1 (compilador nativo) é a versão `latest`, mas `typescript-eslint` 8.76 exige `< 6.1` e `openapi-typescript` 7.13 declara `^5.x`. O SvelteKit 3 aceita `^6 || ^7.1`.

## Decisão
- Fixar TypeScript **6.0.x**.
- Contratos: o Rust gera `openapi.json` (utoipa), versionado em `docs/api/`. Os tipos TS são gerados dele com `openapi-typescript` e consumidos com `openapi-fetch`. Se o spike da Etapa 2 mostrar incompatibilidade com o TS 6, usar `@hey-api/openapi-ts` com versão exata.
- O CI falha se o spec mudar sem regenerar os tipos.

## Consequências
- Migrar para o TS 7 quando `typescript-eslint` e o gerador de tipos o suportarem (nova ADR).

## Resultado do spike (2026-12-21)
- `openapi-typescript` 7.13.0 gera os tipos normalmente com o TypeScript 6.0.3, e o `svelte-check` os aceita sem erros. Fica com ele, com `openapi-fetch` 0.17.0 como cliente; o fallback `@hey-api/openapi-ts` não foi necessário.
- O `pnpm install` mostra um aviso esperado: `1 peer dependency has issues: typescript`, porque o gerador declara `typescript ^5.x`. O aviso é conhecido e aceito; rever ao atualizar o gerador ou o TypeScript.
- Fluxo: `cargo run -- openapi > docs/api/openapi.json` e depois `pnpm api:types`. O CI regenera os dois e falha se houver diferença.
