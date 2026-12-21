# ADR-0010 — PostgreSQL 18 e UUID v7

- **Status:** aceita (2026-12-20)

## Contexto
Em 2026-12-20 existem PostgreSQL 19.0 (lançado em 2026-11-19) e 18.7 (suporte até 2030-11).

## Decisão
- PostgreSQL **18.x** (`postgres:18.7-alpine3.25`).
- Chaves primárias `uuid DEFAULT uuidv7()` (nativo no 18): ordenadas no tempo, índices mais compactos, sem expor sequência.
- Dinheiro em `numeric(14,2)`, quantidade em `numeric(12,3)`; nunca ponto flutuante.

## Consequências
- Reavaliar o PostgreSQL 19 quando tiver algumas versões de correção (fim de 2027).
