# ADR-0008 — Multi-tenancy com RLS e tenant na URL

- **Status:** aceita (2026-12-20)

## Contexto
Isolamento entre empresas é requisito crítico. Guardar o "tenant ativo" só na sessão faz duas abas abertas em empresas diferentes gravarem na empresa errada.

## Decisão
- Banco e schema únicos, coluna `tenant_id` em toda tabela de empresa, com FKs compostas `(tenant_id, id)`.
- **Três barreiras:** membership validada pela API; `WHERE tenant_id` explícito nos repositórios; PostgreSQL RLS com `ENABLE` + `FORCE ROW LEVEL SECURITY`.
- O tenant vem do slug na URL (`/t/[slug]`, API `/v1/t/{slug}/...`). A sessão guarda só o último tenant usado.
- O contexto é definido com `set_config('app.tenant_id', $1, true)` dentro de transação (equivalente a `SET LOCAL`). O tipo Rust `TenantTx` só é construído a partir de um contexto validado.
- **Roles do Postgres:** `app_owner` (dono, migrations), `app_user` (runtime, `NOBYPASSRLS`, não dono), `app_admin` (pool exclusivo do módulo admin, com policies de SELECT cross-tenant específicas).
- Links públicos de proposta usam uma função `SECURITY DEFINER` mínima que só resolve `(tenant_id, proposal_id)` a partir do hash do token.

## Consequências
- Teste automatizado falha se uma tabela com `tenant_id` não tiver RLS habilitado.
- Acesso indevido retorna 404, não 403, para não confirmar a existência do recurso.
