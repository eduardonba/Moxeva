# Resultados de testes de segurança

Registro cronológico do que foi executado, onde e com qual resultado. Só entra aqui o que **de fato rodou**; o que está apenas configurado aparece como pendente.

## 2026-12-22 — Etapa 3, correções da revisão final, ambiente local Windows

Cada correção tem um teste que falhou antes e passou depois.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Web — integridade de dados | Campo de dinheiro: Enter envia o valor da tela; valor trocado por fora aparece; texto inválido é marcado e nunca vira campo vazio | `money-input.svelte.spec.ts` | Passou |
| Web — disponibilidade | Paginação com lista vazia ou página fora do intervalo não derruba a tela | `pagination.svelte.spec.ts`, `pagination.spec.ts` | Passou |
| Web — disponibilidade | Menu com título abre sem erro | `overlays.svelte.spec.ts`, `catalog.e2e.ts` | Passou |
| Web — responsivo | Empresa com 200 caracteres cortada a 375 px (antes a página ia a 1588 px); tema acessível no menu do celular | `layout.svelte.spec.ts` | Passou |
| Web — tabela | Cabeçalho fixo, ordenação anunciada, linha selecionada, estados vazio e carregando, rolagem pelo teclado | `table.svelte.spec.ts` | Passou |
| Web — acessibilidade | Área logada (`/dev/ui/shell`) sem violações WCAG A e AA nos dois temas, em 1280, 800 e 375 px e com o menu aberto. Até aqui o axe só cobria `/dev/ui` | axe, `catalog.e2e.ts` | Passou |
| Web — suítes | 234 testes Vitest e 14 E2E; `svelte-check`, Prettier e ESLint sem avisos | `vitest --run`, Playwright | Passou |

**JavaScript inicial (gzip):** `/` 63,6 KB (+0,1) e `/dev/ui` 142,0 KB (+2,9). O aumento do catálogo vem dos novos estados da tabela e dos exemplos deles; estes valores passam a ser a referência.

## 2026-12-21 — Etapa 3 (Design System), ambiente local Windows

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Web — CSP | Sonda no build de produção: as únicas violações eram de atributos `style` (anunciador do SvelteKit e inputs ocultos do bits-ui); nenhuma de script ou bloco `<style>` | Playwright contra `node build` (Tarefa 1) | Confirmou a condição da ADR-0016 |
| Web — CSP | Diretivas: `script-src` e `style-src` sem `unsafe-inline`/`unsafe-eval`; `style-src-attr 'unsafe-inline'`; `frame-ancestors 'none'` | `home.e2e.ts` | Passou |
| Web — CSP | Nenhuma violação na página inicial e no catálogo com diálogo, lista e toast abertos | `csp.e2e.ts`, `catalog.e2e.ts` | Passou |
| Web — acessibilidade | Catálogo completo sem violações WCAG 2.0/2.1/2.2 A e AA nos temas claro e escuro | axe (`@axe-core/playwright`), `catalog.e2e.ts` | Passou após correção (achado 1) |
| Web — contraste | Todos os pares de texto e borda dos tokens com o mínimo exigido (4,5:1 texto, 3:1 elementos gráficos) nos dois temas | Vitest, `tokens.spec.ts` | Passou |
| Web — movimento | Durações zeradas com `prefers-reduced-motion: reduce` | `tokens.spec.ts`, `catalog.e2e.ts` | Passou |
| Web — responsivo | Área logada sem rolagem horizontal em 375, 768 e 1280 px; título de 200 caracteres cortado a 375 px | `catalog.e2e.ts`, `layout.svelte.spec.ts` | Passou |
| Web — tema | HTML já chega com `data-theme` do cookie (sem script, sem piscar); escolha persiste após recarregar | `theme.e2e.ts` | Passou |
| Web — exposição | `/dev/ui` e `/dev/ui/shell` retornam 404 no build de produção | `theme.e2e.ts` | Passou |
| Web — estilos | Nenhuma cor literal, classe de paleta do Tailwind ou variante `dark:` fora dos tokens | `no-raw-styles.spec.ts` | Passou (pegou um hex num comentário; corrigido) |
| Web — tipos e lint | `svelte-check`, Prettier e ESLint com regras de tipo | `pnpm run check`, `pnpm run lint` | Passou (0 erros, 0 avisos) |
| Web — suítes | 213 testes Vitest (servidor e componentes no Chromium) e 12 E2E | `vitest --run`, `pnpm run test:e2e` | Passou |

**Orçamento de JavaScript inicial (referência).** Primeira medição, `pnpm run build` e `pnpm run bundle:report`; ultrapassar estes valores exige justificativa (design, seção 8):

| Rota | Arquivos JS | JS inicial (gzip) |
|---|---:|---:|
| `/` | 12 | 63,5 KB |
| `/dev/ui` | 15 | 139,1 KB |

O gráfico (LayerChart) fica fora desses números: é um chunk de 251 KB (sem gzip) carregado sob demanda, e nenhum chunk estático das rotas contém código dele (verificado no build, Tarefa 12).

### Achados

1. **Contraste da descrição do alerta.** O axe mediu o texto da descrição do alerta de sucesso, no tema claro, abaixo de 4,5:1: o componente aplicava `opacity-90` sobre um par de cores medido sem opacidade. Corrigido removendo a opacidade.
2. **`aria-label` proibido no Wordmark.** O nome da marca era um `<span>` com `aria-label`, proibido em elemento sem papel (ARIA 1.2). Removido; o nome já é texto visível.
3. **Testes de navegador e recursos da máquina.** O Chromium dos testes não conecta, ou os cliques estouram o tempo, quando a máquina está com pouca memória livre (medido: 877 MB de 12 GB), na primeira execução a frio, com lint ou outra suíte rodando ao mesmo tempo, ou com um `vite dev` encerrado à força deixando `node_modules/.vite/lock` para trás. Rodando sozinhas, com memória disponível e sem lock órfão, todas as suítes passam. Mitigações: tempo de conexão da Vitest em 120 s e limite por teste do Playwright em 60 s.

### Comandos executados

```
pnpm --filter web run check
pnpm --filter web run lint
pnpm --filter web exec vitest --run
pnpm --filter web run test:e2e
pnpm --filter web run build && pnpm --filter web run bundle:report
```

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
| cargo-deny, cargo audit, pnpm audit, Gitleaks, Semgrep, Trivy, CodeQL | Rodam no GitHub Actions; repositório ainda não publicado |
| Containers não-root, read-only e sem capabilities | Docker ainda não instalado (ADR-0013) |
| OWASP ZAP | Exige ambiente de homologação (Etapa 7) |
