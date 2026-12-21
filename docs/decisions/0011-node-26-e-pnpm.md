# ADR-0011 — Node 26 LTS nas imagens e pnpm

- **Status:** aceita (2026-12-20)

## Decisão
- Imagens Docker do frontend com `node:26-alpine` (LTS ativa). O Node 24 LTS local continua funcionando para desenvolvimento.
- Gerenciador de pacotes **pnpm** (workspaces, lockfile estrito, `--frozen-lockfile` no CI), fixado em `packageManager` no `package.json` da raiz.

## Consequências
- `engines.node` aceita `>=24` para não forçar atualização local imediata.
