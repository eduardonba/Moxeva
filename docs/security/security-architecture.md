# Arquitetura de segurança

> Referências: OWASP Top 10:2025, OWASP ASVS 5.0.0 (nível 2 como alvo), OWASP API Security Top 10:2023 e OWASP Cheat Sheet Series.
> Este documento descreve controles implementados e planejados. **Não é uma declaração de conformidade**: nenhuma avaliação formal foi feita.

Última revisão: 2026-12-21 (Etapa 2, fundação técnica).

## 1. Visão geral e limites de confiança

```mermaid
flowchart LR
    subgraph Internet["Internet (não confiável)"]
        B[Navegador]
        P[Visitante de link público]
    end
    subgraph Edge["Borda"]
        C[Proxy TLS<br/>Caddy — produção]
    end
    subgraph App["Rede interna (Docker internal)"]
        W[SvelteKit<br/>BFF]
        A[API Rust<br/>Axum]
        D[(PostgreSQL<br/>RLS)]
    end
    B -- HTTPS --> C
    P -- HTTPS --> C
    C -- HTTP --> W
    W -- "HTTP /api/* (allowlist)" --> A
    A -- "app_user (NOBYPASSRLS)" --> D
```

| Limite | Quem está de cada lado | Controles no limite |
|---|---|---|
| L1: Internet → borda | Qualquer pessoa → infraestrutura | TLS, HSTS (planejado, Etapa 7) |
| L2: borda → SvelteKit | Requisição HTTP → servidor de interface | CSP com nonce, headers de segurança, verificação de Origin em métodos que alteram dados, limite de corpo do adapter-node |
| L3: SvelteKit → API | BFF → regras de negócio | Destino fixo (sem SSRF), allowlist de headers nos dois sentidos, X-Forwarded-For e X-Request-Id definidos pelo BFF, timeout |
| L4: API → banco | Aplicação → dados | Role `app_user` sem BYPASSRLS e sem posse das tabelas, consultas parametrizadas, contexto de tenant com `SET LOCAL` |

A API **não tem porta pública**: só o SvelteKit a alcança (rede `internal` no Compose). O navegador fala com uma única origem, o que dispensa CORS (ADR-0001).

## 2. Controles implementados (Etapa 2)

### API (Rust)
| Controle | Onde | Verificação |
|---|---|---|
| Erros padronizados (RFC 9457) sem detalhes internos; erro de banco só no log | `apps/api/src/shared/error.rs` | `tests/http.rs` (404 e 503) |
| Headers: `nosniff`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY`, `Cache-Control: no-store`, CSP `default-src 'none'` fora de dev | `shared/middleware.rs` | `tests/http.rs` |
| Limite de corpo (1 MiB), timeout por requisição, limite global de concorrência (512), captura de panic | `shared/middleware.rs` | `tests/http.rs` (413) |
| Request id (UUID) propagado em resposta e logs | `shared/middleware.rs` | `tests/http.rs` |
| `Authorization` e `Cookie` marcados como sensíveis (não aparecem nos logs de trace) | `shared/middleware.rs` | revisão de código |
| Segredos de configuração com `Debug` redigido; suporte a `*_FILE` (Docker secrets) | `shared/config.rs` | teste unitário `secret_nao_aparece_no_debug` |
| Documentação OpenAPI (`/docs`, `/openapi.json`) só em desenvolvimento | `app.rs` | `tests/http.rs` |
| Sem `unsafe` (`#![forbid(unsafe_code)]` via lint do Cargo) | `Cargo.toml` | compilação |

### Banco
| Controle | Onde | Verificação |
|---|---|---|
| Roles separadas: `app_owner` (migrations), `app_user` (runtime), `app_admin` (admin); todas `NOSUPERUSER NOBYPASSRLS` | `database/init/01-roles.sql` | revisão; execução local |
| `REVOKE ALL ON SCHEMA public FROM PUBLIC` | `01-roles.sql` | revisão |
| Contexto de tenant só por transação (`set_config(..., true)`), `app_current_tenant()` falha fechado (NULL sem contexto) | migration `foundation` | `tests/migrations.rs` |
| `CREATEDB` só em dev/CI (`02-dev-only.sql`) | `database/init` | revisão |

### Frontend / BFF (SvelteKit)
| Controle | Onde | Verificação |
|---|---|---|
| CSP com nonce: `script-src` e `style-src` sem `unsafe-inline` nem `unsafe-eval`; só `style-src-attr 'unsafe-inline'` (atributos `style` de bits-ui, LayerChart, svelte-sonner e do SvelteKit, ADR-0016); `frame-ancestors 'none'`, `object-src 'none'` | `apps/web/vite.config.ts` | e2e `home.e2e.ts` (diretivas), `csp.e2e.ts` e `catalog.e2e.ts` (nenhuma violação na home e no catálogo com diálogo, lista e toast abertos) |
| Tema por cookie `moxeva-theme` (`light`/`dark`/`system`, valores fora da lista viram `system`), aplicado no servidor sem script inline | `src/lib/theme/theme.ts`, `src/hooks.server.ts` | `theme.spec.ts`, `theme.e2e.ts` |
| Catálogo `/dev/ui` só em dev ou com `UI_CATALOG=enabled`; 404 no build de produção | `src/routes/dev/ui/+layout.server.ts` | `catalog.spec.ts`, `theme.e2e.ts` |
| `nosniff`, `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy`, `COOP` | `src/hooks.server.ts` | e2e |
| Proxy `/api/*`: host de destino fixo, só GET/POST/PUT/PATCH/DELETE, Origin obrigatório em métodos que alteram dados, allowlist de headers, sem `Location`/`Server` vazando, 502/504 genéricos | `src/lib/server/api/proxy.ts` | `proxy.spec.ts` (9 testes) |
| Variáveis de ambiente privadas validadas na inicialização; a URL da API nunca chega ao navegador | `src/env.ts` | `svelte-check` |

### Infraestrutura e cadeia de dependências
| Controle | Onde |
|---|---|
| Imagens com versão fixa, multi-stage, runtime distroless (API) e Alpine sem pnpm (web), usuários não-root | `infra/docker/*.Dockerfile` |
| `read_only`, `cap_drop: [ALL]`, `no-new-privileges`, limites de CPU/memória, rede interna para API e banco | `compose.yaml` |
| `.env` fora do Git e fora do contexto de build | `.gitignore`, `.dockerignore` |
| Actions fixadas por SHA, `permissions: contents: read` por padrão, `persist-credentials: false` | `.github/workflows/*` |
| cargo-deny, cargo audit, pnpm audit, Gitleaks, Semgrep, Trivy (+ SBOM), CodeQL, Dependabot | `.github/` |

## 3. Controles planejados (por etapa)

| Etapa | Controle |
|---|---|
| 4 — Autenticação | Argon2id; sessão opaca de 256 bits com hash SHA-256 no banco; cookie `__Host-sid` HttpOnly/Secure/SameSite=Lax; rotação após login e mudança de privilégio; expiração por inatividade e absoluta; rate limit por IP e por conta; mensagens genéricas; tokens de uso único para verificação de e-mail e reset (ADR-0009) |
| 4 — Autorização | RBAC por empresa; permissões resolvidas por requisição; regras anti-escalonamento; teste que varre o inventário de rotas e falha sem guarda explícito (BFLA) |
| 4 — Multi-tenancy | Tabelas de tenant com `ENABLE` + `FORCE ROW LEVEL SECURITY`; `TenantTx` obrigatório nos repositórios; teste que falha se alguma tabela com `tenant_id` estiver sem RLS; 404 uniforme (ADR-0008) |
| 4 | Verificação de `Origin`/`Sec-Fetch-Site` também na API (defesa em profundidade além do BFF); confiança em `X-Forwarded-For` só vindo do BFF |
| 5 — Propostas públicas | Token de 256 bits com hash no banco, expiração, revogação, rate limit, `noindex`, resposta idêntica para inválido/expirado/revogado |
| 5 — PDF | Autorização antes de gerar; Typst sem acesso a rede ou arquivos; semáforo e timeout (ADR-0007) |
| 6 — Auditoria | Trilha `audit_logs` append-only (sem UPDATE/DELETE para `app_user`), separada dos logs operacionais |
| 7 — Produção | TLS e HSTS no Caddy, Docker secrets, imagens por digest, backups com teste de restauração, OWASP ZAP contra o ambiente de homologação |

## 4. Princípios

1. **O servidor decide.** Validação, autorização e tenant são verificados na API; o frontend só melhora a experiência.
2. **Falhar fechado.** Sem contexto de tenant, nenhuma linha; sem Origin válido, nenhuma escrita; erro inesperado, resposta genérica.
3. **Defesa em profundidade.** Cada ameaça crítica tem pelo menos duas barreiras independentes.
4. **Menor privilégio.** Roles de banco, containers, tokens do CI e permissões de usuário com o mínimo necessário.
5. **Nada sensível em logs.** Senhas, cookies, tokens, segredos e documentos pessoais nunca são registrados.
