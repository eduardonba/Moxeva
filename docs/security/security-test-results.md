# Resultados de testes de segurança

Registro cronológico do que foi executado, onde e com qual resultado. Só entra aqui o que **de fato rodou**; o que está apenas configurado aparece como pendente.

## 2026-12-21 — Etapa 2 (fundação técnica), ambiente local Windows

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| API — exposição de dados | Rota inexistente retorna problem+json sem detalhes internos | `cargo test` (`tests/http.rs`) | Passou |
| API — exposição de dados | Banco fora do ar retorna 503 genérico | `cargo test` | Passou |
| API — headers | `nosniff`, `no-referrer`, `DENY`, `no-store` e `x-request-id` presentes | `cargo test` | Passou |
| API — DoS | Corpo acima de 1 MiB rejeitado com 413 | `cargo test` | Passou |
| API — exposição | `/docs` e `/openapi.json` retornam 404 fora de desenvolvimento | `cargo test` | Passou |
| API — segredos | `Secret` não aparece em `Debug` | `cargo test` (unitário) | Passou |
| Banco — multi-tenancy | Sem contexto, `app_current_tenant()` é NULL | `cargo test` (`tests/migrations.rs`, banco efêmero) | Passou |
| Banco — multi-tenancy | Contexto vale só dentro da transação e volta a NULL após o commit na mesma conexão | `cargo test` | Passou |
| API — qualidade | Lints do Clippy com `-D warnings` | `cargo clippy` | Passou (0 avisos) |
| API — em execução | `/health/live` e `/health/ready` 200 com o banco real; 404 em problem+json; headers presentes | `curl` contra `127.0.0.1:8080` | Passou |
| BFF — SSRF | Caminhos `../`, `//host`, `http://host` e codificados mantêm o host da API | Vitest (`proxy.spec.ts`) | Passou |
| BFF — CSRF | POST sem Origin ou com Origin de outro site retorna 403 e não chega à API | Vitest | Passou |
| BFF — headers | `Authorization`, `Host`, `X-Forwarded-For` e `X-Request-Id` do cliente não são repassados; IP e id definidos pelo servidor | Vitest | Passou |
| BFF — exposição | `Server` e `Location` da API não vazam; vários `Set-Cookie` preservados | Vitest | Passou |
| BFF — exposição | API fora do ar gera 502 sem detalhes de rede; tempo limite gera 504 | Vitest | Passou |
| Web — tipos | Tipos e componentes sem erros | `svelte-check` | Passou (0 erros, 0 avisos) |
| Web — lint | Prettier e ESLint (regras com tipos) | `pnpm lint` | Passou |
| Contrato | `openapi.json` regenerado do código e tipos TS regenerados idênticos aos versionados | `cargo run -- openapi`, `pnpm api:types` | Passou |
| Web — headers | CSP com nonce, sem `unsafe-inline`, com `frame-ancestors 'none'`; `nosniff`, `DENY`, COOP, Permissions-Policy | `curl` contra o build de produção (2026-12-20) | Passou |
| Integração — BFF → API → banco | Build de produção do web + API local: página mostra "API: disponível"; `GET /api/health/ready` 200 com `x-request-id` | `curl` | Passou |
| Integração — CSRF | `POST /api/*` sem Origin e com Origin de outro site: 403 sem chegar à API; mesma origem: repassado | `curl` | Passou |
| Integração — CORS | `OPTIONS /api/*` retorna 405, sem headers `Access-Control-*` | `curl` | Passou |
| Integração — SSRF | `/api/http:%2F%2Fevil.example%2F` chega à própria API (404), nunca a outro host | `curl` | Passou |
| Configuração | Variáveis privadas validadas no build e na inicialização | `vite build` | Passou após correção (ver achado 1) |
| CI e Compose | YAML de workflows, Dependabot e Compose válido; âncora de hardening aplicada ao `migrate` | `js-yaml` | Passou |

### Achados

1. **Conflito de nome de variável de ambiente.** A variável `API_TIMEOUT_MS` já existia no ambiente (usada por outra ferramenta, com valor `900000`) e derrubou o build pela validação de `src/env.ts`. Corrigido renomeando para `BFF_API_TIMEOUT_MS`. Lição: variáveis do projeto usam prefixo específico.
2. **Falha intermitente em `format.spec.ts`** (formatação de moeda): falhou uma vez numa rodada com a CPU em 100%, sem a mensagem capturada; passou em 8 execuções seguintes, isoladas e completas. Fica em observação; se voltar a ocorrer, capturar a saída completa.

### Pendentes (configurados, ainda não executados)

| Item | Motivo |
|---|---|
| Teste de componente e E2E (Playwright) | Navegador do Playwright não instalado localmente; rodam no CI |
| cargo-deny, cargo audit, pnpm audit, Gitleaks, Semgrep, Trivy, CodeQL | Rodam no GitHub Actions; repositório ainda não publicado |
| Containers não-root, read-only e sem capabilities | Docker ainda não instalado (ADR-0013) |
| OWASP ZAP | Exige ambiente de homologação (Etapa 7) |
