# ADR-0006 — Catálogo único e snapshots de itens

- **Status:** aceita (2026-12-20)

## Contexto
Itens de orçamento e proposta referenciam produtos ou serviços. Duas tabelas exigiriam duas FKs anuláveis ou uma referência polimórfica sem integridade referencial.

## Decisão
- Uma tabela `catalog_items` com `kind` (`product` | `service`). Os domínios `products` e `services` existem como módulos-fachada que compartilham o repositório.
- Itens de orçamento e proposta guardam um **snapshot** (nome, descrição, unidade, preço) no momento da criação. A proposta pode nascer de um orçamento e congela seus itens.

## Consequências
- (+) FK simples, sem duplicação de código, histórico imutável dos documentos.
- (−) Campos específicos de um tipo ficam anuláveis ou em `jsonb` validado.
