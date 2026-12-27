# Etapa 1 — Relatório técnico de planejamento

**Produto:** MicroSaaS de gestão comercial (clientes, catálogo, orçamentos, propostas)
**Data da análise:** 2026-12-20
**Status:** planejamento. Nada foi implementado. Aguardando aprovação.

> Versões consultadas hoje direto nos registros oficiais (npm registry, crates.io, nodejs.org, postgresql.org, Docker Hub, canal estável do Rust). Onde a lista inicial de requisitos diverge do que existe hoje, a divergência está sinalizada como **decisão pendente** (seção 16).

---

## Sumário

1. [Ferramentas e versões do ambiente](#1-ferramentas-e-versões-do-ambiente)
2. [Compatibilidade da stack](#2-compatibilidade-da-stack)
3. [Arquitetura proposta](#3-arquitetura-proposta)
4. [Estrutura de pastas](#4-estrutura-de-pastas)
5. [Organização dos módulos](#5-organização-dos-módulos)
6. [Modelo inicial do banco de dados](#6-modelo-inicial-do-banco-de-dados)
7. [Estratégia de multi-tenancy](#7-estratégia-de-multi-tenancy)
8. [Autenticação e autorização](#8-autenticação-e-autorização)
9. [Design System](#9-design-system)
10. [Bibliotecas recomendadas](#10-bibliotecas-recomendadas)
11. [Estratégia de segurança](#11-estratégia-de-segurança)
12. [Estratégia de testes](#12-estratégia-de-testes)
13. [Docker](#13-docker)
14. [Roadmap](#14-roadmap)
15. [Riscos técnicos](#15-riscos-técnicos)
16. [Decisões pendentes](#16-decisões-pendentes)

---

## 1. Ferramentas e versões do ambiente

### 1.1 Máquina local (Windows 11 Pro 10.0.26200)

| Ferramenta | Situação | Observação |
|---|---|---|
| Node.js | **v24.22.1** instalado | LTS "Krypton", em manutenção até abr/2028. A LTS ativa hoje é a **26.15.1**. |
| npm | 11.19.1 | — |
| pnpm | **ausente** | Recomendado para o monorepo (D11). |
| Git | 2.55.0 | — |
| GitHub CLI | 2.108.0 | — |
| Rust / Cargo / rustup | **ausente** | Bloqueia a Etapa 2. |
| Docker / Compose | **ausente** | Bloqueia a Etapa 2. |
| WSL2 | **ausente** | Necessário para o Docker Desktop no Windows. |
| PostgreSQL (psql) | ausente | Não precisa ser instalado localmente: roda em container. |
| sqlx-cli, cargo-audit, cargo-deny, Semgrep, Trivy, Gitleaks | ausentes | Instalados na Etapa 2 (localmente ou só no CI). |

**Conclusão:** o ambiente ainda não suporta o desenvolvimento. Antes da Etapa 2 é preciso instalar (D10):

1. **WSL2** (`wsl --install`) e uma distro Ubuntu.
2. **Docker Desktop** com backend WSL2.
3. **Rust via rustup**: dentro do WSL (recomendado) ou nativo no Windows. No Windows nativo, o rustup também exige o Visual Studio Build Tools (MSVC).
4. **pnpm** (via `corepack enable`, que ainda vem com o Node 24/26).

Recomendação: manter o código **dentro do sistema de arquivos do WSL** (`~/code/...`). Bind mounts de `C:\` em containers Linux são muito mais lentos e atrapalham o hot reload do Vite e a compilação do Rust.

### 1.2 Versões atuais das tecnologias (consulta de 2026-12-20)

**Runtime e infraestrutura**

| Item | Última versão | Recomendação |
|---|---|---|
| Rust stable | 1.100.1 (2026-11-25) | Fixar via `rust-toolchain.toml` |
| PostgreSQL | 19.0 (2026-11-19), 18.7 | **18.x** (D12) |
| Node.js LTS | 26.15.1 (ativa), 24.24.0 (manutenção) | **26 LTS** nas imagens (D13) |
| Imagem Rust | `rust:1.100.1-slim-trixie` | Builder |
| Imagem Postgres | `postgres:18.7-alpine3.25` | — |

**Frontend (npm)**

| Pacote | Versão | Peer deps relevantes |
|---|---|---|
| svelte | 5.62.0 | — |
| @sveltejs/kit | **3.5.3** (linha 2.x em manutenção: 2.70.4) | vite ^8, svelte ^5.57.1, typescript ^6 \|\| ^7.1, vite-plugin-svelte ^7 |
| @sveltejs/vite-plugin-svelte | 7.3.3 | vite ^8 |
| @sveltejs/adapter-node | 6.0.7 | kit ^3 |
| vite | 8.4.4 | — |
| typescript | 7.1.2 (latest), **6.0.3** | ver 2.2 |
| tailwindcss / @tailwindcss/vite | 4.3.5 | vite ^5–^8 |
| shadcn-svelte (CLI) / bits-ui | 1.8.2 / 2.24.3 | svelte ^5.33 |
| phosphor-svelte | 3.1.1 | svelte ^5 (`@phosphor-icons/svelte` **não existe** no npm) |
| zod | 4.6.7 | — |
| sveltekit-superforms / formsnap | 3.1.0 / 2.1.0 | kit ^2.12 \|\| ^3, zod ^3.25 \|\| ^4 |
| @tanstack/svelte-query | 6.4.12 | svelte ^5.25 (API com runes) |
| layerchart | 2.17.0 | svelte ^5.57 |
| mode-watcher / svelte-sonner | 1.1.0 / 1.2.3 | svelte ^5 |
| vitest / @vitest/browser-playwright | 5.1.2 | vite ^6–^8 |
| @playwright/test | 1.66.1 | — |
| svelte-check | 4.8.1 | typescript ^5 \|\| ^6 \|\| ^7.1 |
| typescript-eslint | 8.76.0 | **typescript < 6.1** |
| openapi-typescript / openapi-fetch | 7.13.0 / 0.17.0 | **typescript ^5.x** |
| @hey-api/openapi-ts | 0.99.0 | typescript >=5.5 (aceita 6) |
| @fontsource-variable/inter / geist | 5.3.2 / 5.3.1 | — |

**Backend (crates.io)**

| Crate | Versão | Observação |
|---|---|---|
| axum / axum-extra | 0.8.9 / 0.12.6 | — |
| tokio | 1.54.2 | — |
| tower / tower-http | 0.5.3 / 0.7.1 | — |
| serde | 1.0.230 | — |
| sqlx | **0.9.1** | MSRV 1.94; features `postgres`, `runtime-tokio`, `tls-rustls`, `uuid`, `time`, `rust_decimal`, `migrate`, `macros` |
| validator | 0.21.0 | — |
| tracing / tracing-subscriber | 0.1.45 / 0.3.24 | — |
| utoipa / utoipa-axum / utoipa-scalar | **6.0.0** / 0.3.0 / 0.4.0 | utoipa-axum requer axum ^0.8.4 ✔ |
| argon2 (RustCrypto) | 0.6.0 | Argon2id |
| rust_decimal | 1.43.0 | dinheiro |
| uuid | 1.29.3 | v7 |
| time | 0.3.55 | — |
| thiserror | 2.0.21 | — |
| rand | 0.10.5 | tokens (CSPRNG do SO) |
| tower_governor | 0.8.0 | axum ^0.8 ✔. Última atualização em ago/2025 (avaliar, ver 15) |
| lettre | 0.11.26 | e-mail SMTP |
| typst | 0.15.1 | candidato para PDF (D8) |
| cargo-deny | 0.22.3 | supply chain |

---

## 2. Compatibilidade da stack

### 2.1 Matriz validada

| Combinação | Status |
|---|---|
| Svelte 5.62 + SvelteKit 3.5 + Vite 8.4 + vite-plugin-svelte 7.3 | ✔ peers satisfeitos |
| SvelteKit 3 + adapter-node 6 | ✔ |
| SvelteKit 3 + Superforms 3.1 + Zod 4 + Formsnap 2.1 | ✔ (Superforms declara `kit ^3`) |
| shadcn-svelte 1.8 / bits-ui 2.24 + Svelte 5 + Tailwind 4 | ✔ |
| TanStack Query 6 + Svelte 5 (runes) | ✔ |
| LayerChart 2.17 + Svelte ≥5.57 | ✔ |
| Vitest 5 + Vite 8 | ✔ |
| Axum 0.8 + Tokio 1.54 + Tower 0.5 + tower-http 0.7 | ✔ |
| utoipa 6 + utoipa-axum 0.3 + Axum 0.8 | ✔ |
| SQLx 0.9 + PostgreSQL 18 + rust_decimal/uuid/time | ✔ |
| Rust 1.100 ≥ MSRV de todas as crates acima | ✔ |

### 2.2 Incompatibilidades encontradas

1. **TypeScript 7.1 (latest) vs ecossistema.** O SvelteKit 3 e o svelte-check já aceitam o TS 7, mas o `typescript-eslint` exige `< 6.1` e o `openapi-typescript` declara `^5.x`.
   → **Proposta:** fixar **TypeScript 6.0.x**, a última linha do compilador em JS, que o SvelteKit aceita (`^6`). Migrar para o 7 quando o lint e o gerador de tipos suportarem (D2).
2. **Gerador de tipos OpenAPI.** Mesmo com o TS 6, o `openapi-typescript` declara peer `^5.x` (provavelmente funciona, mas sem garantia). O `@hey-api/openapi-ts` aceita o TS 6, porém está em 0.x, com breaking changes frequentes.
   → **Proposta:** spike na Etapa 2. Padrão `openapi-typescript` + `openapi-fetch`, com fallback para `@hey-api/openapi-ts` em versão exata fixada (D2).
3. **`@phosphor-icons/svelte` não existe no npm.** O pacote Svelte do Phosphor é o **`phosphor-svelte`** (comunidade, com link no site oficial do Phosphor; 3.1.1, compatível com Svelte 5).
   → Precisa ser decidido, porque a lista inicial de requisitos nomeia outro pacote (D3).
4. **Pacote npm `geist`** declara peer `next` (feito para Next.js). Se a escolha for Geist, usar `@fontsource-variable/geist`, sem nenhuma dependência de React/Next.
5. **SvelteKit 3 é major recente.** A lista inicial de requisitos diz apenas "SvelteKit". Os peers do ecossistema escolhido já suportam a v3, então recomendo a v3, e não a 2.70 de manutenção (D1).

---

## 3. Arquitetura proposta

### 3.1 Visão geral: monólito modular com BFF fino

```
                ┌─────────────────────────── rede "edge" ─────────────────────────┐
Navegador ──TLS──► [proxy TLS — só em prod: Caddy] ──► web (SvelteKit / Node, SSR)  │
                └──────────────────────────────────────────────┬──────────────────┘
                                                               │ HTTP interno + cookie de sessão repassado
                ┌─────────────────────────── rede "internal" (internal: true) ─────┐
                │  api (Rust / Axum)  ──SQLx pool (role app_user)──►  db (Postgres) │
                │        └──pool admin (role app_admin, só módulo admin)──┘         │
                └───────────────────────────────────────────────────────────────────┘
```

**Decisão recomendada (D7): o SvelteKit como BFF (Backend-for-Frontend) fino.**

- O navegador fala apenas com **uma origem** (o SvelteKit). A API Rust fica **somente na rede interna**, sem porta pública.
- `load` e **form actions** (Superforms) rodam no servidor SvelteKit e chamam a API Rust repassando o cookie de sessão.
- Para buscas interativas no cliente (TanStack Query), uma única rota `src/routes/api/[...path]/+server.ts` faz **proxy transparente** para a API: sem lógica, com allowlist de métodos, limite de corpo e repasse de cookie.
- **Toda regra de negócio, autorização, validação e persistência fica no Rust.** O Node atua só como runtime de SSR e proxy, como a lista inicial de requisitos permite.

**Por quê:**

- **CSRF:** origem única. Cookie `SameSite=Lax` + verificação de origem nativa do SvelteKit nas form actions + verificação de `Origin` na API.
- **CSP:** mais simples, sem `connect-src` para outro domínio. Não há CORS para manter em produção.
- **Superfície de ataque menor:** a API não é exposta.
- **Custo:** um salto de rede interno a mais (desprezível) e o proxy para manter (≈50 linhas).

**Alternativa:** um reverse proxy (Caddy) roteia `/api/*` direto para o Rust e o navegador chama a API sem passar pelo Node. É mais performático para chamadas do cliente, mas expõe a API e complica o SSR autenticado. Fica como evolução, se houver necessidade medida.

### 3.2 Princípios

- **Monólito modular:** um binário Rust e um app SvelteKit. Domínios isolados por módulo, comunicando-se por interfaces de serviço, nunca por acesso direto a repositórios de outro domínio.
- **API stateless:** a sessão é opaca e validada no Postgres a cada request. Escala horizontal possível sem Redis (ao custo de uma consulta indexada por request).
- **Contrato único:** o Rust gera o OpenAPI (utoipa) e o `openapi.json` é versionado no repositório. Os tipos TS são gerados a partir dele, e o CI falha se o spec mudar sem regenerar os tipos.
- **Fonte única da regra de cálculo:** totais de orçamentos e propostas são calculados **somente no Rust**. O frontend mostra prévia via endpoint `POST /budgets/preview` com debounce, sem duplicar a lógica em TS (regra 17 da lista inicial de requisitos).
- **Versionamento da API:** prefixo `/v1`.

### 3.3 Fluxo de uma requisição autenticada e com tenant

1. O navegador chama `GET /t/acme/clientes` no SvelteKit.
2. O `hooks.server.ts` lê o cookie `__Host-sid` e chama `GET /v1/me` na API, com cache por request.
3. O `+page.server.ts` chama `GET /v1/t/acme/customers?page=1`.
4. Na API, cada camada valida uma coisa:
   1. **Middleware de sessão:** hash do token → `user_sessions`, verifica expiração e revogação.
   2. **Extrator `TenantContext`:** resolve o slug `acme` → `tenant_id` e verifica uma membership **ativa** do usuário. Carrega as permissões efetivas.
   3. **Guarda de permissão:** `customers.read`.
   4. Abre uma **transação**, executa `SELECT set_config('app.tenant_id', $1, true)` e, só então, a query. O RLS filtra como segunda barreira.
5. A resposta JSON é paginada.

---

## 4. Estrutura de pastas

```
/
├── apps/
│   ├── web/                         # SvelteKit 3
│   │   ├── src/
│   │   │   ├── routes/
│   │   │   │   ├── (public)/        # login, cadastro, recuperar senha, verificar e-mail, aceitar convite
│   │   │   │   ├── (app)/t/[tenant]/   # área autenticada, escopada por empresa
│   │   │   │   │   ├── dashboard/  clientes/  produtos/  servicos/
│   │   │   │   │   ├── orcamentos/  propostas/  equipe/  configuracoes/  assinatura/
│   │   │   │   ├── (app)/conta/     # perfil, sessões ativas, troca de empresa
│   │   │   │   ├── (admin)/admin/   # administração da plataforma
│   │   │   │   ├── p/[token]/       # visualização pública de proposta
│   │   │   │   └── api/[...path]/   # proxy fino para a API Rust
│   │   │   ├── lib/
│   │   │   │   ├── components/ui/   # primitivos (shadcn-svelte customizados)
│   │   │   │   ├── components/layout/  # sidebar, header, page-header, breadcrumbs
│   │   │   │   ├── features/<domínio>/ # componentes + lógica de UI por domínio
│   │   │   │   ├── services/        # cliente da API (openapi-fetch), wrappers server-only
│   │   │   │   ├── schemas/         # Zod (validação de UX; a API revalida)
│   │   │   │   ├── stores/          # estado compartilhado (.svelte.ts com runes)
│   │   │   │   ├── types/           # inclui api.generated.ts (gerado, não editado)
│   │   │   │   ├── utils/           # formatação de moeda/data pt-BR etc.
│   │   │   │   ├── config/          # config pública
│   │   │   │   └── server/          # código server-only (sessão, chamadas à API)
│   │   │   ├── app.css              # tokens do Design System (Tailwind v4 @theme)
│   │   │   └── hooks.server.ts
│   │   ├── tests/  e2e/
│   │   └── package.json
│   └── api/                         # Rust / Axum
│       ├── src/
│       │   ├── main.rs              # subcomandos: serve | migrate | healthcheck
│       │   ├── app.rs               # composição do Router e das camadas Tower
│       │   ├── core/                # config, db, error, security, middleware, telemetry, extract, pagination, money
│       │   └── modules/<domínio>/   # routes.rs handlers.rs service.rs repository.rs model.rs dto.rs
│       ├── tests/                   # testes de integração (isolamento de tenant etc.)
│       ├── .sqlx/                   # cache offline de queries (versionado)
│       └── Cargo.toml
├── database/
│   ├── migrations/                  # SQLx migrations (reversíveis: .up.sql / .down.sql)
│   ├── init/                        # criação de roles do Postgres (executado 1x)
│   └── seeds/                       # dev/demo (dados marcados como demonstração)
├── docs/
│   ├── architecture/                # visão geral, C4, diagrama ER
│   ├── decisions/                   # ADRs (ADR-0001-....md)
│   ├── specs/                       # specs por funcionalidade (SDD)
│   ├── security/                    # os 6 documentos exigidos + checklists por módulo
│   ├── api/                         # openapi.json + guia
│   └── planning/                    # este relatório e o roadmap
├── infra/
│   ├── docker/                      # api.Dockerfile, web.Dockerfile
│   ├── caddy/                       # Caddyfile (produção)
│   └── zap/                         # regras do OWASP ZAP baseline
├── scripts/                         # gen-types, db-reset, seed, check-all
├── .github/  workflows/  dependabot.yml  CODEOWNERS  PULL_REQUEST_TEMPLATE.md
├── compose.yaml                     # base (dev e prod compartilham)
├── compose.override.yaml            # dev (aplicado automaticamente pelo `docker compose up`)
├── compose.prod.yaml                # produção
├── .env.example  rust-toolchain.toml  pnpm-workspace.yaml  README.md  CONTRIBUTING.md  LICENSE
```

**Justificativas:**

- `compose.yaml` fica na raiz para que `docker compose up --build` funcione sem `-f`, como a lista inicial de requisitos exige. Os Dockerfiles ficam em `infra/docker`.
- As migrations ficam fora de `apps/api` (`database/migrations`): são um ativo compartilhado, revisado à parte. O binário as embute com `sqlx::migrate!("../../database/migrations")`.
- Rotas em **português** na UI (público brasileiro) e API em **inglês** (convenção técnica).
- O **tenant vai na URL** (`/t/[tenant]`), não na sessão, para evitar o bug clássico de duas abas com empresas diferentes gravando na empresa errada (ver 7.3).
- `apps/api` começa como **crate único**. Quando o PDF entrar (Etapa 5), o módulo de renderização vira um crate separado num workspace, para isolar o tempo de compilação do Typst.

---

## 5. Organização dos módulos

### 5.1 Backend: camadas por domínio

| Camada | Responsabilidade | Não pode |
|---|---|---|
| `routes.rs` | Registro de rotas + anotações utoipa | Conter lógica |
| `handlers.rs` | Extrair, validar (validator) e chamar o service; mapear para DTO | Acessar o banco |
| `service.rs` | Regras de negócio, autorização por objeto, transações, auditoria | Montar SQL |
| `repository.rs` | SQL parametrizado (`sqlx::query_as!`), recebe `&mut Transaction` | Decidir regras |
| `model.rs` | Entidades de domínio | Derivar `Deserialize` de entrada |
| `dto.rs` | Contratos HTTP de entrada e saída (`ToSchema`) | Expor campos internos |

**Anti mass assignment:** DTOs de entrada são structs dedicadas com `#[serde(deny_unknown_fields)]` e **nunca** contêm `tenant_id`, `id`, `created_by`, `status` de aprovação, roles etc.

`core/` contém:

- `AppError`: enum com `thiserror`, mapeado para respostas **RFC 9457 (problem+json)**, sem stack trace e com `request_id`.
- Config tipada lida do ambiente (com suporte a `*_FILE` para Docker secrets).
- Extratores: `CurrentUser`, `TenantContext`, `RequirePermission`, `PlatformAdmin`.
- Paginação: `page`/`per_page`, com limite máximo de 100.
- Tipo `Money` sobre `rust_decimal`.
- Camadas Tower: request-id, trace, timeout, limite de corpo, limite de concorrência, compressão, security headers e rate limiting.

### 5.2 Domínios e responsabilidades

| Domínio | Responsabilidade | Depende de |
|---|---|---|
| `auth` | Cadastro, login, logout, sessões, verificação de e-mail, reset de senha | users, tenants, audit |
| `users` | Perfil, troca de senha, sessões do próprio usuário | audit |
| `tenants` | Empresa (dados, configurações, numeração de documentos) | memberships, subscriptions |
| `memberships` | Vínculos usuário↔empresa, convites, remoção, troca de empresa | permissions, audit |
| `permissions` | Roles, permissões, resolução das permissões efetivas | — |
| `customers` | Clientes, contatos, histórico de relacionamento | audit |
| `products` / `services` | Catálogo (ver D5: uma tabela `catalog_items`, dois módulos-fachada) | audit |
| `budgets` | Orçamentos, itens, cálculo de totais, PDF | customers, catalog |
| `proposals` | Propostas, links públicos, aprovação/rejeição, eventos, PDF | budgets, customers |
| `dashboard` | Agregações somente leitura | customers, budgets, proposals |
| `subscriptions` | Planos, assinatura (simulada), limites por plano | tenants |
| `audit` | Escrita append-only e leitura filtrada de auditoria | — |
| `admin` | Visão cross-tenant (pool dedicado), gestão de planos | todos (somente leitura, exceto planos/assinaturas) |

### 5.3 Frontend

- `features/<domínio>/` agrupa os componentes de tela e a lógica de UI do domínio, como `features/budgets/BudgetItemsEditor.svelte` e `features/budgets/budget-form.schema.ts`.
- `components/ui/` guarda apenas primitivos visuais, sem conhecimento de domínio.
- Dados iniciais vêm do `+page.server.ts` (SSR). O TanStack Query entra só onde há interatividade remota: busca de cliente com autocomplete, prévia de totais, feed de atividades. Se, ao implementar, o uso ficar marginal, ele não entra (avaliação na Etapa 5).

---

## 6. Modelo inicial do banco de dados

### 6.1 Convenções

- **PK:** `uuid DEFAULT uuidv7()`. A função é nativa do PostgreSQL 18. UUID v7 é ordenado no tempo, o que dá índices B-tree mais compactos que v4 e não expõe sequência.
- Todas as tabelas de empresa têm `tenant_id uuid NOT NULL REFERENCES tenants`, mais **FK composta** `(tenant_id, id)` quando uma tabela de tenant referencia outra. Isso impede, no nível do banco, que um item aponte para um cliente de outra empresa.
- Timestamps em `timestamptz`: `created_at` e `updated_at`, mantido por trigger.
- **Dinheiro:** `numeric(14,2)` + `rust_decimal`. **Quantidade:** `numeric(12,3)`. **Percentual:** `numeric(5,2)` com `CHECK (0..100)`. Nunca `float`.
- Moeda: `char(3)` por tenant (padrão `BRL`). Sem conversão entre moedas na v1.
- Arredondamento: **meio para cima (comercial)** a 2 casas, por linha e depois no total. A regra fica documentada em spec e testada.
- **Concorrência otimista:** coluna `version int` em customers, catalog_items, budgets e proposals. O cliente envia a versão e a API devolve 409 em caso de conflito.
- **Soft delete:** só onde há justificativa. Clientes e itens de catálogo usam `archived_at`, porque são referenciados por documentos históricos. Orçamentos e propostas nunca são apagados fisicamente depois de enviados.
- Textos com `CHECK (length(...) <= N)` como defesa em profundidade.
- **Snapshots:** itens de orçamento e proposta copiam nome, descrição e preço do catálogo no momento da criação. Alterar o catálogo não muda documentos já emitidos.

### 6.2 Tabelas

**Identidade e sessão (sem RLS de tenant; acesso só pelo módulo auth)**

- `users`: id, email (`citext` UNIQUE), password_hash, name, email_verified_at, failed_login_count, locked_until, created_at, updated_at
- `user_sessions`: id, user_id, **token_hash** (`bytea` UNIQUE, SHA-256 do token), created_at, last_seen_at, idle_expires_at, absolute_expires_at, revoked_at, ip (inet), user_agent
- `auth_tokens` *(nova, justificada)*: id, user_id, purpose (`email_verification` | `password_reset`), token_hash UNIQUE, expires_at, used_at. Uma tabela para os dois tokens de uso único, que têm o mesmo ciclo de vida.
- `platform_admins` *(nova, justificada)*: user_id PK, granted_at, granted_by. Concedida **só por CLI/seed**, nunca via API. Fica separada de `users` para que um mass assignment em `users` nunca promova alguém.

**Empresas, membros e permissões**

- `tenants`: id, slug UNIQUE, name, legal_name, document (CPF/CNPJ opcional, só cadastral), currency, timezone, next_budget_number, next_proposal_number, created_at
- `tenant_memberships`: id, tenant_id, user_id, status (`active` | `suspended`), joined_at. UNIQUE(tenant_id, user_id)
- `tenant_invitations` *(nova, justificada, exigida pelo 8.7)*: id, tenant_id, email, role_id, token_hash, invited_by, expires_at, accepted_at, revoked_at
- `roles`: id, tenant_id NULL (NULL = role de sistema: owner/admin/member/viewer), key, name. Roles customizadas por empresa ficam para o futuro.
- `permissions`: id, key UNIQUE (`customers.read`, `proposals.send`, `members.manage`...), description
- `role_permissions`: role_id, permission_id
- `membership_roles`: membership_id, role_id, tenant_id (para RLS)

**Comercial**

- `customers`: id, tenant_id, kind (`person` | `company`), name, document, email, phone, address (jsonb validado), notes, archived_at, version
- `customer_contacts`: id, tenant_id, customer_id, name, role, email, phone, is_primary
- `catalog_items` *(substitui `products` + `services`, ver D5)*: id, tenant_id, kind (`product` | `service`), sku, name, description, unit (`un`, `h`, `mês`...), unit_price, status (`active` | `inactive`), archived_at, version
- `budgets`: id, tenant_id, number (UNIQUE por tenant), customer_id, title, status (`draft` | `final` | `archived`), currency, discount_type, discount_value, subtotal, discount_total, total, valid_until, notes, created_by, version
- `budget_items`: id, tenant_id, budget_id, catalog_item_id NULL, position, name, description, unit, quantity, unit_price, discount_type, discount_value, line_total
- `proposals`: id, tenant_id, number, budget_id NULL, customer_id, title, intro_text, terms_text, status (`draft` | `sent` | `viewed` | `approved` | `rejected` | `expired` | `canceled`), currency, subtotal, discount_total, total, expires_at, sent_at, decided_at, decision_name, decision_note, created_by, version
- `proposal_items`: snapshot dos itens, mesma estrutura de `budget_items`
- `proposal_share_links` *(nova, justificada: vários links por proposta, revogáveis)*: id, tenant_id, proposal_id, token_hash UNIQUE, expires_at, revoked_at, created_by, last_accessed_at, access_count
- `proposal_events`: id, tenant_id, proposal_id, type (`created` | `updated` | `sent` | `link_created` | `link_revoked` | `viewed` | `approved` | `rejected` | `expired` | `pdf_exported`), actor_user_id NULL, actor_kind (`user` | `public` | `system`), ip_hash, metadata jsonb, created_at. Append-only.

**Assinaturas**

- `plans`: id, key, name, price_monthly, limits jsonb (`max_users`, `max_customers`, `max_proposals_month`), is_active. Global, sem RLS.
- `subscriptions`: id, tenant_id UNIQUE, plan_id, status (`trialing` | `active` | `past_due` | `canceled`), current_period_start, current_period_end, provider (`simulated`), provider_ref

**Auditoria**

- `audit_logs`: id, tenant_id NULL (NULL = evento de plataforma), actor_user_id, action, entity_type, entity_id, ip_hash, user_agent, changes jsonb (campos sensíveis já redigidos), request_id, created_at. A role `app_user` tem apenas `INSERT` e `SELECT`, e um trigger bloqueia UPDATE e DELETE.

### 6.3 Diagrama ER (inicial)

```mermaid
erDiagram
    users ||--o{ user_sessions : has
    users ||--o{ auth_tokens : has
    users ||--o| platform_admins : "may be"
    users ||--o{ tenant_memberships : joins
    tenants ||--o{ tenant_memberships : has
    tenants ||--o{ tenant_invitations : issues
    tenant_memberships ||--o{ membership_roles : has
    roles ||--o{ membership_roles : assigned
    roles ||--o{ role_permissions : grants
    permissions ||--o{ role_permissions : in
    tenants ||--o{ customers : owns
    customers ||--o{ customer_contacts : has
    tenants ||--o{ catalog_items : owns
    customers ||--o{ budgets : receives
    budgets ||--o{ budget_items : contains
    catalog_items ||--o{ budget_items : "snapshot of"
    budgets ||--o{ proposals : "originates"
    customers ||--o{ proposals : receives
    proposals ||--o{ proposal_items : contains
    proposals ||--o{ proposal_share_links : "shared via"
    proposals ||--o{ proposal_events : logs
    plans ||--o{ subscriptions : defines
    tenants ||--|| subscriptions : has
    tenants ||--o{ audit_logs : records
```

### 6.4 Índices previstos (principais)

- `(tenant_id, created_at DESC)` em todas as tabelas listáveis, para paginação.
- `customers (tenant_id, lower(name))` + índice trigram (`pg_trgm`) para busca.
- `budgets/proposals (tenant_id, status, created_at DESC)` para filtros e dashboard.
- `proposals (tenant_id, number)` UNIQUE.
- `user_sessions (token_hash)` UNIQUE, `(user_id) WHERE revoked_at IS NULL`.
- `proposal_share_links (token_hash)` UNIQUE.
- `audit_logs (tenant_id, created_at DESC)`, `(actor_user_id, created_at DESC)`.

---

## 7. Estratégia de multi-tenancy

### 7.1 Modelo

Banco único, schema único, coluna `tenant_id` + **RLS**. É o modelo correto para MicroSaaS: custo baixo, migrations únicas e isolamento garantido pelo banco.

### 7.2 Três barreiras independentes

1. **Aplicação: resolução do contexto.** O tenant vem do slug na URL. A API resolve o slug e **exige membership ativa** do usuário da sessão. O `tenant_id` do frontend nunca é aceito como verdade: os DTOs nem têm esse campo.
2. **Aplicação: queries.** Todo repository recebe o `TenantContext` e inclui `WHERE tenant_id = $1` explicitamente.
3. **Banco: RLS.** Mesmo que 1 e 2 falhem, o Postgres filtra.

### 7.3 Por que o tenant vai na URL, e não só na sessão

Com o "tenant ativo" guardado na sessão, um usuário com duas abas (empresa A e empresa B) que troca de empresa numa aba passa a gravar na empresa errada na outra. Com o slug na URL, cada requisição carrega o contexto explicitamente, e a autorização é revalidada sempre. A sessão guarda apenas o **último tenant usado**, para redirecionar após o login.

### 7.4 Implementação do RLS

- **Roles do Postgres**, criadas em `database/init`:
  - `app_owner`: dono das tabelas, usado **só** pelas migrations.
  - `app_user`: runtime da API. `NOSUPERUSER NOBYPASSRLS`, sem DDL e **não é dono das tabelas** (donos ignoram o RLS por padrão).
  - `app_admin`: pool exclusivo do módulo admin. Também `NOBYPASSRLS`; policies específicas dão a ele SELECT cross-tenant apenas nas tabelas necessárias (D9).
- Todas as tabelas de tenant usam `ENABLE ROW LEVEL SECURITY` **e** `FORCE ROW LEVEL SECURITY`.
- Policy padrão:
  ```sql
  CREATE POLICY tenant_isolation ON customers
    FOR ALL TO app_user
    USING      (tenant_id = (SELECT current_setting('app.tenant_id', true))::uuid)
    WITH CHECK (tenant_id = (SELECT current_setting('app.tenant_id', true))::uuid);
  ```
  O `(SELECT ...)` faz o Postgres avaliar a função uma vez por query, e não por linha. Sem contexto definido, `current_setting` retorna NULL e **nenhuma linha aparece** (fail-closed).
- **Definição do contexto:** sempre dentro de transação, com `SELECT set_config('app.tenant_id', $1, true)`. O `true` = `SET LOCAL` faz o valor morrer no fim da transação, o que **elimina vazamento de contexto entre requisições** que reutilizam a mesma conexão do pool. A API nunca usa `SET` de sessão.
- No Rust, um tipo `TenantTx<'_>` só pode ser construído a partir de um `TenantContext` validado e já executa o `set_config`. Repositórios de tenant só aceitam `TenantTx`, então esquecer o contexto vira **erro de compilação**.
- **Links públicos de proposta:** a requisição não tem tenant. Uma função `SECURITY DEFINER` mínima, `resolve_share_token(token_hash bytea)`, retorna apenas `(tenant_id, proposal_id)` se o link for válido (não expirado, não revogado). Ela tem `search_path` fixo e `EXECUTE` concedido só a `app_user`. A API então abre uma `TenantTx` com esse tenant e lê **apenas** aquela proposta.

### 7.5 Testes de isolamento (obrigatórios, com `#[sqlx::test]` e banco efêmero)

Fixture com dois tenants (A, B) e usuários em cada um. Para cada recurso: listar, ler por id, atualizar, excluir, exportar PDF, criar com FK de outro tenant, manipular slug e id. O resultado esperado é sempre 404 (não 403, para não confirmar a existência do recurso) e zero linhas alteradas. Há também testes **diretos no banco**, sem a camada de aplicação, que provam que o RLS bloqueia por conta própria: com o contexto A, `SELECT` em dados de B retorna vazio e `INSERT` com `tenant_id` de B falha.

---

## 8. Autenticação e autorização

### 8.1 Autenticação

| Item | Decisão |
|---|---|
| Senha | **Argon2id**, parâmetros iniciais m=19 MiB, t=2, p=1 (mínimo do OWASP), calibrados para ~100–250 ms no hardware alvo. PHC string permite rehash transparente no login. Política: mín. 12 caracteres, máx. 128, sem regras de composição; checagem opcional contra senhas vazadas (k-anonymity) em etapa futura. |
| Sessão | Token opaco de **256 bits** (CSPRNG). No banco, só o **SHA-256** do token. Cookie `__Host-sid`: `HttpOnly; Secure; SameSite=Lax; Path=/`. Sem JWT: revogação imediata, nada sensível no cliente e nada em localStorage. |
| Expiração | Inatividade de 7 dias e absoluta de 30 dias (usuários comuns). Contas admin: 30 min de inatividade e 8 h absolutas. |
| Rotação | Novo token após login, troca de senha, aceite de convite e mudança de role. |
| Revogação | Logout (sessão atual), "sair de todos os dispositivos", reset de senha (revoga todas) e remoção de membership. |
| Brute force | Rate limit por IP e por conta. Backoff progressivo após 5 falhas e bloqueio temporário de 15 min após 10. Hash fictício quando o e-mail não existe (tempo constante). |
| Enumeração | Mensagens genéricas em login, cadastro e reset ("Se o e-mail existir, enviaremos instruções"). |
| Verificação de e-mail | Token de uso único, 24 h. Sem e-mail verificado não é possível enviar propostas nem convidar membros. |
| Reset de senha | Token de uso único, 30 min. Invalida tokens anteriores e revoga sessões. |
| E-mail | `lettre` (SMTP). **Mailpit** no ambiente de dev. Provedor de produção a definir (D14). |
| MFA | Fora da v1. Planejado (TOTP) e prioritário para `platform_admins`. |

### 8.2 Autorização (RBAC por empresa)

- **Roles de sistema:** `owner`, `admin`, `member` (vendas), `viewer`.
- **Permissões granulares:** `<recurso>.<ação>`, como `customers.read`, `customers.write`, `catalog.write`, `budgets.write`, `proposals.send`, `proposals.export`, `members.manage`, `roles.assign`, `tenant.settings`, `billing.manage`, `audit.read`.
- As permissões efetivas são resolvidas a cada request, em uma query indexada. O frontend recebe a lista **só para esconder botões**: a API sempre revalida.
- **Autorização por objeto:** o service confirma que o recurso pertence ao tenant (RLS + WHERE) e, quando aplicável, à regra de propriedade (ex.: `viewer` não edita).
- **Autorização por propriedade:** DTOs de saída por role quando necessário (ex.: `viewer` não vê o custo interno, se esse campo existir no futuro).
- **Anti-escalonamento:**
  - Ninguém altera as próprias roles.
  - Só é possível atribuir roles cujas permissões você já possui.
  - Somente `owner` concede `owner`.
  - Não é possível remover ou rebaixar o **último owner**.
  - Toda mudança de role é auditada e rotaciona as sessões do afetado.
- **Admin da plataforma:** extrator `PlatformAdmin` (consulta `platform_admins`), rotas em `/v1/admin/*` num sub-router separado e pool `app_admin`. Toda ação é auditada.

---

## 9. Design System

### 9.1 Direção visual proposta: "precisão comercial"

Uma ferramenta que deve parecer um **instrumento de trabalho confiável**, não um dashboard de template:

- **Base neutra levemente quente** (cinzas com matiz de pedra, não o slate azulado padrão do shadcn). Diferencia o produto e é mais confortável em uso prolongado.
- **Uma única cor de acento**, usada com parcimônia: ação primária, foco e seleção. Proposta inicial: um **verde-petróleo profundo** (associado a "aprovado" e a dinheiro sem cair no verde-neon de fintech). A cor final fica em aberto (D15).
- **Cores semânticas de status** dessaturadas e consistentes em todo o produto (rascunho, enviado, visualizado, aprovado, rejeitado, expirado), sempre com **ponto + rótulo**, nunca só cor (acessibilidade).
- **Bordas hairline (1px) em vez de sombras.** Sombras só para camadas flutuantes (popover, modal, toast).
- **Raio pequeno:** 6px em controles, 8px em painéis.
- **Números como protagonistas:** valores monetários em algarismos tabulares, alinhados à direita, com moeda em peso menor.
- **Assinatura visual:** a **proposta renderizada como documento**: página com proporções de papel, tipografia editorial e logo do cliente. É a tela que o cliente final vê e o maior diferencial percebido do produto.
- **Dashboard sem "mural de cards":** uma faixa única de indicadores separados por divisórias, um gráfico principal com propósito (evolução de valor proposto × aprovado), um funil de conversão e um feed de atividades.

### 9.2 Tokens (CSS variables + Tailwind v4 `@theme`, cores em OKLCH)

| Grupo | Tokens |
|---|---|
| Cor (primitivos) | `--stone-50…950`, `--accent-50…950`, `--red/amber/green/blue-*` |
| Cor (semânticos) | `--bg`, `--bg-subtle`, `--surface`, `--surface-raised`, `--border`, `--border-strong`, `--text`, `--text-muted`, `--text-subtle`, `--accent`, `--accent-fg`, `--focus-ring`, `--status-{draft,sent,viewed,approved,rejected,expired}` |
| Tipografia | `--font-sans`, `--font-mono`; escala `xs 12 / sm 13 / base 14 / md 16 / lg 18 / xl 22 / 2xl 28 / 3xl 36`; `--leading-*`, `--tracking-*` |
| Espaçamento | Escala de 4px (`--space-0…16`) |
| Raio | `--radius-sm 4`, `--radius 6`, `--radius-lg 8`, `--radius-full` |
| Elevação | `--shadow-popover`, `--shadow-modal` (só 2 níveis) |
| Interação | `--state-hover`, `--state-active`, `--state-selected`, `--opacity-disabled` |
| Movimento | `--duration-fast 120ms`, `--duration-base 180ms`, `--ease-out`; respeitar `prefers-reduced-motion` |
| Breakpoints | `sm 640`, `md 768`, `lg 1024`, `xl 1280`, `2xl 1536` |
| Ícones | `--icon-sm 16`, `--icon-md 20`, `--icon-lg 24` |

**Temas:** claro primeiro. O escuro vem por classe `.dark`, que só redefine os tokens semânticos (componentes não mudam). Usa `mode-watcher` para respeitar a preferência do sistema, sem flash na carga. Contraste **WCAG 2.2 AA** verificado nos dois temas: texto ≥ 4.5:1, componentes ≥ 3:1.

### 9.3 Tipografia (D4)

Recomendação: **Inter Variable** (self-hosted via `@fontsource-variable/inter`, licença OFL):

- Legibilidade excelente em 13–14px, que é o tamanho dominante de uma UI densa de gestão.
- `font-feature-settings: "tnum", "cv11", "ss01"`: algarismos tabulares nos valores e alternativas que fogem do visual "Inter padrão".
- Cobertura completa de acentuação pt-BR.

Alternativa: **Geist** (`@fontsource-variable/geist`), mais geométrica e com Geist Mono para números. Porém é fortemente associada à identidade da Vercel, o que contraria o pedido de identidade própria.

Escala: título de página 22/600, subtítulo 16/600, corpo 14/400, secundário 13/400 muted, label 13/500, metadado 12/400, valor financeiro 14–28/600 tabular, indicador (KPI) 28/600 tabular.

### 9.4 Ícones

`phosphor-svelte` (D3), **peso `regular` em todo o produto** e `fill` apenas para o item ativo da navegação. Tamanhos 16 (inline e tabelas), 20 (navegação e botões), 24 (estados vazios). Um wrapper `<Icon>` padroniza tamanho, `aria-hidden` e alinhamento óptico. Sem emojis e sem ícones decorativos sem função.

### 9.5 Componentes

Base **shadcn-svelte** (código copiado para `lib/components/ui`, portanto 100% nosso) e restilizada com os tokens:

- **Formulários:** Button, Input, Select, Textarea, Checkbox, Radio, Switch, campo de moeda (máscara pt-BR) e campo de quantidade.
- **Sobreposição:** Dropdown, Tooltip, Dialog/Modal, Sheet (mobile), Popover, Command palette (Ctrl+K, etapa de refinamento).
- **Dados:** Table (ordenação, seleção, estado vazio, skeleton), Pagination, Badge/StatusPill, Card/Panel, Charts (LayerChart com tokens).
- **Feedback:** Alert, Toast (svelte-sonner), Skeleton, EmptyState com ação primária.
- **Layout:** AppShell, Sidebar (colapsável, vira drawer no mobile), Header com seletor de empresa, PageHeader, Breadcrumbs.

Cada componente nasce com: estados (hover, focus-visible, active, disabled, loading, error), suporte a teclado, rótulos ARIA, teste de componente (Vitest browser mode) e exemplo numa **página interna de catálogo** (`/dev/ui`, só em dev). Não proponho Storybook: seria mais uma ferramenta pesada para manter.

### 9.6 Responsividade

- **Desktop/notebook:** sidebar fixa e tabelas completas.
- **Tablet:** sidebar recolhida (ícones) e colunas secundárias ocultas.
- **Smartphone:** navegação em drawer e tabelas viram listas de linhas compactas. O editor de itens de orçamento ganha um layout empilhado próprio (não é só "encolher a tabela").
- A proposta pública é **mobile-first**, já que o cliente final geralmente abre o link pelo celular.

---

## 10. Bibliotecas recomendadas

Somente o necessário. Cada item tem justificativa; nada além disso entra sem ADR.

**Frontend:** svelte, @sveltejs/kit, adapter-node, vite, typescript 6.0, tailwindcss + @tailwindcss/vite, bits-ui (via shadcn-svelte), phosphor-svelte, zod, sveltekit-superforms + formsnap, @tanstack/svelte-query (condicional), layerchart, mode-watcher, svelte-sonner, @fontsource-variable/inter, openapi-fetch + gerador de tipos. Dev: vitest + @vitest/browser-playwright, @playwright/test, svelte-check, eslint + typescript-eslint + eslint-plugin-svelte, prettier + prettier-plugin-svelte.

**Formatação de moeda e data:** `Intl.NumberFormat` e `Intl.DateTimeFormat` nativos. Sem date-fns ou dayjs.

**Backend:**

- HTTP e runtime: axum, axum-extra (cookies), tokio, tower, tower-http (trace, timeout, limit, cors, compression, request-id, set-header).
- Dados: serde + serde_json, sqlx 0.9, rust_decimal, uuid (v7), time.
- Validação e documentação: validator, utoipa + utoipa-axum + utoipa-scalar (UI da documentação, só em dev ou atrás de autenticação).
- Observabilidade e erros: tracing + tracing-subscriber (JSON em produção), thiserror.
- Segurança: argon2, rand, sha2, subtle (comparação em tempo constante).
- Serviços: lettre, tower_governor (ou limitador próprio, ver 15), typst (PDF, D8).
- Testes: `#[sqlx::test]`, axum-test ou `tower::ServiceExt::oneshot`.

**Deliberadamente fora:** Redis, filas, ORM (SeaORM/Diesel), JWT, Storybook, Kubernetes, microsserviços, serviço externo de PDF.

---

## 11. Estratégia de segurança

Referências: OWASP Top 10:2025, **ASVS 5.0.0 nível 2**, API Security Top 10:2023, Cheat Sheet Series. Nada será declarado "conforme" sem avaliação formal.

### 11.1 Controles por vetor (resumo)

| Vetor | Controle |
|---|---|
| SQL Injection | Apenas `sqlx::query!`/`query_as!` parametrizados e verificados em compilação; proibido `format!` em SQL (regra Semgrep customizada) |
| XSS | Svelte escapa por padrão; `{@html}` **proibido** (lint), exceto em componente auditado com sanitização; CSP com nonce/hash |
| CSRF | Origem única + `SameSite=Lax` + checagem de origem do SvelteKit + verificação de `Origin`/`Sec-Fetch-Site` na API para métodos não seguros |
| BOLA/IDOR | `TenantTx` + `WHERE tenant_id` + RLS + 404 uniforme; testes por recurso |
| BFLA | Guardas de permissão declarados por rota; teste que **varre o inventário de rotas** e falha se alguma rota não tiver guarda explícito (ou `public` explícito) |
| Mass assignment | DTOs dedicados com `deny_unknown_fields`; sem campos privilegiados |
| SSRF | Nenhuma busca de URL externa pelo servidor na v1. Logo de empresa: upload, não URL. O Typst roda sem acesso à rede ou ao sistema de arquivos (resolvedor de arquivos customizado) |
| Path traversal | Uploads com nome aleatório, fora de diretório público, sem uso de nome do cliente em caminhos |
| Open redirect | `?redirectTo` aceita só caminhos relativos internos validados |
| Clickjacking | `frame-ancestors 'none'` |
| DoS / abuso | Limite de corpo (1 MiB padrão; uploads à parte), timeout por request, limite de concorrência, rate limit (IP / usuário / tenant), paginação obrigatória (máx. 100), limite de itens por orçamento (ex.: 500), geração de PDF com semáforo e timeout |
| Exposição de dados | problem+json sem stack trace, logs com redação, DTOs de saída explícitos |
| Deserialização | serde com tipos estritos, sem formatos binários de terceiros |
| Command injection | Nenhuma execução de processo externo (o PDF é gerado in-process) |

### 11.2 Headers

- **API:** `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store` em respostas autenticadas.
- **SvelteKit:** CSP via `kit.csp` (`mode: 'auto'`, nonces no SSR):
  - `default-src 'self'`, `script-src 'self' 'nonce-…'`, `style-src 'self' 'nonce-…'`
  - `img-src 'self' data: blob:`, `connect-src 'self'`, `frame-ancestors 'none'`, `base-uri 'self'`, `form-action 'self'`, `object-src 'none'`
- **Demais headers:** `Strict-Transport-Security` (prod, via Caddy), `Permissions-Policy` restritiva, `Cross-Origin-Opener-Policy: same-origin`.
- Ponto de atenção: transições do Svelte injetam estilos inline, o que pode exigir `style-src-attr 'unsafe-inline'` mínimo. Será medido e documentado.

### 11.3 Postgres, containers, secrets e cadeia de dependências

- **Postgres:** roles separadas (seção 7.4), banco sem porta pública em prod, `log_statement=none` e parâmetros não logados, backups com `pg_dump` agendado + teste de restauração documentado.
- **Containers:** imagens oficiais com versão fixada (digest no prod), multi-stage, `USER` não root, `read_only: true`, `cap_drop: [ALL]`, `no-new-privileges`, tmpfs para `/tmp`, limites de CPU e memória, nada de `privileged` nem docker.sock, scan com Trivy.
- **Secrets:** `.env` fora do Git (`.gitignore` + Gitleaks no pre-commit e no CI). `.env.example` sem valores reais. Docker secrets (`*_FILE`) em prod.
- **LGPD:** IP armazenado como hash com salt para auditoria e eventos públicos. Políticas de retenção (sessões expiradas apagadas após 30 dias; auditoria 1 ano, configurável). Exportação e exclusão de dados do titular planejadas na Etapa 6.
- **Supply chain:** `Cargo.lock` e `pnpm-lock.yaml` versionados, `cargo audit` + `cargo deny` (licenças, advisories, fontes), `pnpm audit`, Dependabot, CodeQL (JS/TS e Rust), Semgrep, Gitleaks, Trivy (fs + imagens + SBOM CycloneDX), GitHub Secret Scanning.

### 11.4 Threat model STRIDE: prioridades (versão completa na Etapa 2)

| Área | Ameaça principal (STRIDE) | Mitigação-chave |
|---|---|---|
| Autenticação | Spoofing por credential stuffing | Argon2id, rate limit, backoff, mensagens genéricas, MFA futuro |
| Multi-tenancy | Information disclosure entre empresas | 3 barreiras + testes automatizados |
| Permissões | Elevation of privilege (auto-promoção) | Regras anti-escalonamento + auditoria |
| Proposta pública | Spoofing / Info disclosure por adivinhação de link | Token de 256 bits, hash no banco, expiração, revogação, rate limit, `noindex`, resposta idêntica para inválido e revogado (o vencido diz que venceu, sem os valores: mudou na Etapa 5) |
| Proposta pública | Repudiation da aprovação | Evento imutável com data, nome informado, IP (hash), UA e versão do documento aprovado (snapshot) |
| Admin | Elevation of privilege | `platform_admins` só via CLI, pool/role separados, sessões curtas, auditoria, MFA prioritário |
| Exportação PDF | Info disclosure / DoS | Autorização antes de gerar, PDF nunca salvo em diretório público, semáforo + timeout |
| Gestão de usuários | Tampering (convite reutilizado) | Token de uso único com expiração, vinculado ao e-mail convidado |

Os seis documentos exigidos em `docs/security/` serão criados na Etapa 2, já com conteúdo inicial real (não esqueletos vazios), e evoluem a cada módulo junto com a checklist de segurança de cada um.

---

## 12. Estratégia de testes

| Camada | Ferramenta | O que cobre |
|---|---|---|
| Unidade (Rust) | `cargo test` | Cálculo monetário (arredondamento, descontos, limites), máquina de estados de proposta, validação de DTOs, política de senha, geração e hash de tokens |
| Integração (Rust) | `#[sqlx::test]` (banco efêmero por teste, migrations aplicadas) | Repositórios, transações, **RLS direto no banco**, constraints |
| Endpoints (Rust) | Router + `oneshot` | Status codes, problem+json, autenticação, **matriz de autorização** (role × endpoint), **isolamento A×B**, mass assignment, paginação, limites de payload, links expirados/revogados |
| Contrato | Diff do `openapi.json` | O CI falha se o spec mudar sem tipos regenerados |
| Unidade (web) | Vitest | Utils (formatação pt-BR), schemas Zod, stores |
| Componentes | Vitest **browser mode** (Playwright) | Primitivos do DS, formulários (erros, envio), editor de itens |
| E2E | Playwright contra o stack do Compose | Cadastro → verificação (Mailpit API) → login → cliente → orçamento → proposta → link público → aprovação; troca de empresa; isolamento visível na UI; acessibilidade com `@axe-core/playwright` nas telas principais |
| Segurança | Semgrep, cargo audit/deny, pnpm audit, Trivy, Gitleaks, CodeQL, **OWASP ZAP baseline** (agendado, contra stack local) | Ver 11 |
| Qualidade | `cargo fmt --check`, `cargo clippy -D warnings`, `svelte-check`, eslint, prettier | — |

**Definição de pronto de uma funcionalidade:** spec aprovada, API implementada e testada (incluindo autorização e isolamento), UI com estados (carregando, vazio, erro), testes passando no CI, checklist de segurança do módulo preenchida e documentação atualizada.

Meta de cobertura: services e cálculos ≥ 80% no backend. Sem perseguir percentual global como métrica de vaidade.

---

## 13. Docker

### 13.1 Serviços (`compose.yaml` + overrides)

| Serviço | Imagem | Rede | Porta publicada | Healthcheck |
|---|---|---|---|---|
| `db` | `postgres:18.7-alpine3.25` | internal | dev: `127.0.0.1:5432` (opcional); prod: nenhuma | `pg_isready` |
| `migrate` | mesma imagem da API (`api migrate`) | internal | — | job único; a `api` depende de `service_completed_successfully` |
| `api` | build multi-stage | internal | dev: `127.0.0.1:8080` (Scalar/OpenAPI); prod: nenhuma | `api healthcheck` (binário próprio, já que a imagem não tem curl) → `/health/ready` (checa o banco) |
| `web` | build multi-stage | edge + internal | dev: `5173` (Vite) / prod: atrás do Caddy | script Node em `/healthz` |
| `mailpit` | `axllent/mailpit` (versão fixada) | internal + porta de UI local | dev: `127.0.0.1:8025` | — (profile `dev`) |
| `caddy` | `caddy` (versão fixada) | edge | 80/443 | só em `compose.prod.yaml` |

### 13.2 Dockerfiles

**API** (`infra/docker/api.Dockerfile`):

1. `chef`: `rust:1.100.1-slim-trixie` + `cargo-chef`, para cache de dependências entre builds.
2. `builder`: `cargo build --release --locked` com `SQLX_OFFLINE=true` (usa o `.sqlx/` versionado, sem banco durante o build).
3. `runtime`: `gcr.io/distroless/cc-debian13:nonroot`, só com o binário. Imagem estimada < 40 MB (sem Typst; com Typst, a medir).

**Web** (`infra/docker/web.Dockerfile`):

1. `deps`: `node:26-alpine` + pnpm, `pnpm install --frozen-lockfile`.
2. `build`: `pnpm build` (adapter-node).
3. `runtime`: `node:26-alpine` só com `build/` + dependências de produção, `USER node`, `NODE_ENV=production`.

### 13.3 Ambientes

- **Dev** (`compose.override.yaml`, aplicado automaticamente): bind mount do código, Vite em hot reload e `cargo watch` (ou rebuild), Mailpit, portas locais em `127.0.0.1`, logs legíveis.
- **Prod** (`compose.prod.yaml`): imagens finais, `read_only`, `cap_drop: [ALL]`, `security_opt: [no-new-privileges:true]`, `deploy.resources.limits` (ex.: api 512 MB, web 384 MB, db 1 GB), Docker secrets, Caddy com TLS automático, sem Mailpit e sem portas de banco ou API.
- **Roles do Postgres:** criadas por script em `database/init/` com senhas lidas de variáveis e secrets. As migrations rodam como `app_owner` e a API como `app_user`.

### 13.4 Comandos documentados no README

```bash
docker compose up --build              # sobe tudo (dev)
docker compose down                    # para
docker compose down -v                 # para e apaga volumes (reset total)
docker compose logs -f api             # logs
docker compose run --rm migrate        # aplica migrations
docker compose exec api api migrate --revert   # reverte a última
pnpm -C apps/web test && cargo test --manifest-path apps/api/Cargo.toml
docker compose -f compose.yaml -f compose.prod.yaml up -d   # produção
```

---

## 14. Roadmap

Cada etapa termina com **critérios de saída** verificáveis e só começa com a anterior aprovada.

| Etapa | Entregas | Critério de saída |
|---|---|---|
| **0. Ambiente** | WSL2, Docker Desktop, rustup, pnpm | `docker run hello-world`, `cargo --version`, `pnpm --version` funcionando |
| **2. Fundação** | Monorepo; SvelteKit 3 + Tailwind 4 + shadcn-svelte; Axum com `/health` e `/v1/me` (stub); Postgres + roles + 1ª migration; Compose dev/prod; geração de tipos OpenAPI; CI (fmt, clippy, test, svelte-check, vitest, build, audit, gitleaks); ADRs 0001–00xx; os 6 docs de segurança iniciais; spike de TS 6 + gerador de tipos | `docker compose up --build` sobe os 3 serviços saudáveis; CI verde; página web consome a API via BFF |
| **3. Design System** | Tokens, tipografia, temas, ícones, primitivos, AppShell/sidebar/header, página `/dev/ui`, estados vazio e skeleton | Catálogo de componentes revisado; contraste AA verificado; testes de componente |
| **4. Segurança e autenticação** | Cadastro, verificação, login/logout, reset, sessões, tenants, memberships, convites, RBAC, RLS, troca de empresa, auditoria base, rate limiting | **Suíte de isolamento e autorização verde**; checklist de segurança do módulo; E2E do fluxo de conta |
| **5. Módulos comerciais** | Clientes → Catálogo → Orçamentos (cálculo + prévia) → Propostas (links, aprovação, eventos) → PDF → Dashboard | Cada módulo com spec, API, UI, testes e checklist; E2E do fluxo comercial completo |
| **6. Admin e assinaturas** | Planos, assinatura simulada, limites por plano, área admin, auditoria consultável, retenção/LGPD | Limites aplicados no backend com testes; admin isolado e auditado |
| **7. Testes e refinamento** | ZAP baseline, revisão de threat model, testes de carga leves (k6 ou oha) para dados reais de desempenho, revisão visual e de acessibilidade, performance | Relatório `security-test-results.md`; zero vulnerabilidades críticas ou altas abertas sem justificativa |
| **8. Documentação e portfólio** | README com capturas, diagramas C4 e ER, guia de instalação, demo com seed marcado como demonstração, CONTRIBUTING | Repositório apresentável e instalável do zero seguindo só o README |

**Sugestão de MVP demonstrável** (fim da Etapa 5): conta + empresa + clientes + catálogo + orçamento + proposta com link público e aprovação + PDF + dashboard. Admin e assinaturas vêm depois, sem bloquear a demonstração.

---

## 15. Riscos técnicos

| # | Risco | Prob. | Impacto | Mitigação |
|---|---|---|---|---|
| R1 | **Ambiente local inexistente** (Rust, Docker e WSL ausentes; Windows) | Certa | Alto | Etapa 0 guiada; desenvolvimento dentro do WSL; tudo também roda via Compose |
| R2 | **Ecossistema TS 7 dividido** | Alta | Médio | Fixar TS 6.0; ADR com gatilho de migração |
| R3 | **SvelteKit 3 recente**: bibliotecas podem ficar atrás | Média | Médio | Peers já verificados; versões exatas no lockfile; Dependabot agrupado; testes E2E como rede de segurança |
| R4 | **Erros sutis de RLS**: dono da tabela ignora o RLS, contexto vaza no pool, policy esquecida em tabela nova | Média | **Crítico** | `FORCE RLS`, role de runtime sem ownership, `SET LOCAL` obrigatório via tipo `TenantTx`, **teste que falha se alguma tabela com `tenant_id` não tiver RLS habilitado** (consulta ao catálogo `pg_class`/`pg_policies`) |
| R5 | **Macros SQLx exigem banco ou `.sqlx`** no build | Alta | Baixo | `cargo sqlx prepare` versionado; CI com `--check` |
| R6 | **PDF com Typst**: tempo de compilação, tamanho do binário, API instável entre versões | Média | Médio | Crate isolado, versão exata, testes de snapshot dos PDFs; alternativa documentada (D8) |
| R7 | **Rate limiting em memória** não é compartilhado entre réplicas | Baixa na v1 | Médio | Uma réplica na v1; interface de limitador abstrata; Postgres ou Redis só com necessidade concreta. Avaliar `tower_governor` (sem release desde ago/2025) vs. limitador próprio simples |
| R8 | **CSP estrita × transições do Svelte** | Média | Baixo | Medir na Etapa 3; exceção mínima documentada |
| R9 | **Escopo grande para uma pessoa** | Alta | Alto | Etapas incrementais, MVP definido, specs curtas e objetivas |
| R10 | **Entregabilidade de e-mail** (verificação, reset, convites) | Média | Médio | Mailpit em dev; provedor SMTP com SPF/DKIM/DMARC em prod (D14) |
| R11 | **Valor jurídico do "aceite"** da proposta pública | Média | Médio | Registrar evidências (snapshot, timestamp, IP hash, UA, nome); deixar claro na UI que é aceite comercial, não assinatura digital certificada |
| R12 | **Utoipa 6 é major recente** | Baixa | Baixo | Versão exata; o spec gerado é testado no CI |
| R13 | **Desempenho do RLS** em tabelas grandes | Baixa | Médio | `(SELECT current_setting(...))`, índices iniciados por `tenant_id`, `EXPLAIN` nas queries críticas na Etapa 7 |

---

## 16. Decisões pendentes

As decisões marcadas com ★ precisam ser tomadas antes da Etapa 2. As demais seguem a recomendação.

| ID | Decisão | Recomendação |
|---|---|---|
| ★ D1 | SvelteKit **3.5** (atual) ou 2.70 (manutenção) | **SvelteKit 3** |
| ★ D2 | TypeScript **6.0** (compatível com lint e gerador) ou 7.1 | **TS 6.0**, migrar depois; gerador `openapi-typescript`, com fallback `@hey-api/openapi-ts` após spike |
| ★ D3 | Ícones: `phosphor-svelte` no lugar do inexistente `@phosphor-icons/svelte` | **phosphor-svelte 3.x** |
| ★ D4 | Fonte: Inter ou Geist | **Inter Variable** (tnum + alternativas) |
| ★ D5 | Produtos e serviços em **uma tabela** `catalog_items(kind)` com dois módulos-fachada, ou duas tabelas | **Uma tabela**: FK simples em itens de orçamento, sem polimorfismo, menos duplicação |
| D6 | Orçamento → proposta: a proposta nasce de um orçamento (opcional) e **congela snapshot** dos itens | Conforme seção 6 |
| ★ D7 | Topologia: **SvelteKit como BFF** (API só interna) ou navegador → API via reverse proxy | **BFF** |
| ★ D8 | PDF: **Typst embutido** no Rust, Chromium headless (Gotenberg, +1 serviço pesado) ou printpdf (baixo nível) | **Typst**: sem processo externo, sem rede, tipografia de qualidade |
| D9 | Acesso admin cross-tenant: role `app_admin` com policies de SELECT específicas e pool próprio | Conforme seção 7.4 |
| ★ D10 | Ambiente: WSL2 + Docker Desktop + Rust no WSL | **Sim**: falta instalar |
| D11 | Gerenciador de pacotes: pnpm ou npm | **pnpm** (workspaces, lockfile estrito) |
| D12 | PostgreSQL 18.7 ou 19.0 (lançado há 1 mês) | **18.x** (maduro; já tem `uuidv7()`); reavaliar o 19 no fim de 2027 |
| D13 | Node nas imagens: 26 LTS (ativa) ou 24 LTS (manutenção, a instalada) | **26 LTS** nas imagens; o 24 local funciona |
| D14 | Provedor de e-mail em produção | Adiar até a Etapa 7; Mailpit em dev |
| ★ D15 | **Nome do produto e cor de acento** da identidade | A definir (comparar 5 nomes e 3 paletas na Etapa 3) |
| D16 | Idioma e moeda: só pt-BR / BRL na v1, com textos centralizados (pronto para i18n) | Sim |
| D17 | Licença do repositório (portfólio): MIT, AGPL ou proprietária "source-available" | Escolha comercial; para vender, MIT não serve |
| D18 | Tenant no caminho da URL (`/t/[slug]`) ou só na sessão | **URL** (seção 7.3) |
| D19 | Hospedagem de produção (VPS com Compose, Fly.io etc.) | Adiar até a Etapa 7; Compose + Caddy em VPS como padrão |

---

### Próximo passo

Com as decisões ★ tomadas, o trabalho começa pela **Etapa 0** (guia de instalação do ambiente) e em seguida a **Etapa 2: fundação técnica**, primeiro registrando estas decisões como ADRs em `docs/decisions/`.
