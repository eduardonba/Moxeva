# Checklist de segurança

Uma funcionalidade só é considerada concluída quando todos os itens aplicáveis estão marcados **e verificados por teste ou revisão registrada**. Itens não aplicáveis são marcados com `n/a` e o motivo.

## 1. Checklist geral (copiar para cada módulo)

- [ ] **Autenticação:** rotas protegidas exigem sessão válida; rotas públicas estão marcadas como públicas de forma explícita.
- [ ] **Autorização no backend:** cada handler declara a permissão exigida; o frontend só esconde botões.
- [ ] **Autorização por objeto:** o recurso pertence ao tenant da URL (TenantTx + `WHERE tenant_id` + RLS).
- [ ] **Autorização por propriedade:** campos sensíveis só aparecem para quem pode vê-los (DTO de saída explícito).
- [ ] **Validação de entrada no servidor:** DTOs com `validator` e `deny_unknown_fields`; limites de tamanho e quantidade.
- [ ] **Mass assignment:** DTOs de entrada não contêm `tenant_id`, `id`, `role`, `created_by` nem campos privilegiados.
- [ ] **SQL:** apenas consultas parametrizadas (`sqlx::query!`/`query_as!`); nenhum `format!` montando SQL.
- [ ] **Isolamento entre tenants:** testes de listar, ler, alterar, excluir e exportar com usuário de outra empresa retornam 404 e não alteram linhas.
- [ ] **Paginação** obrigatória em listagens (máximo 100 por página).
- [ ] **Erros:** problem+json sem detalhes internos; 404 (não 403) para recurso de outro tenant.
- [ ] **Logs:** sem senhas, cookies, tokens, segredos ou documentos pessoais; eventos relevantes registrados.
- [ ] **Auditoria:** alterações comerciais e de permissão geram registro em `audit_logs`.
- [ ] **Rate limit / abuso:** endpoints caros ou sensíveis têm limite.
- [ ] **Segredos:** nenhum segredo no código, nos testes ou nos fixtures versionados.
- [ ] **Dependências novas:** justificadas, com licença permitida pelo `deny.toml` e sem vulnerabilidade alta ou crítica conhecida.
- [ ] **Threat model:** ameaças do módulo adicionadas ou atualizadas em `threat-model.md`.
- [ ] **Resultados registrados** em `security-test-results.md`.

## 2. Checklists por módulo

### Fundação técnica (Etapa 2)

- [x] API: erros problem+json sem detalhes internos — `tests/http.rs`
- [x] API: headers de segurança e request id — `tests/http.rs`
- [x] API: limite de corpo, timeout, limite de concorrência — `tests/http.rs` (corpo) e revisão (demais)
- [x] API: OpenAPI e `/docs` só em desenvolvimento — `tests/http.rs`
- [x] API: segredos de configuração redigidos no `Debug` — teste unitário
- [x] Banco: roles separadas sem BYPASSRLS; runtime não é dono das tabelas — `01-roles.sql`
- [x] Banco: contexto de tenant só dentro da transação — `tests/migrations.rs`
- [x] Web: CSP com nonce sem `unsafe-inline` em scripts e blocos `<style>`; só atributos `style` liberados (ADR-0016) — e2e por diretiva e sem violações na home e no catálogo
- [x] Web: acessibilidade WCAG 2.2 AA sem violações automáticas (axe) nos temas claro e escuro, no catálogo e na área logada — `catalog.e2e.ts`
- [x] Web: contraste dos pares de cor verificado nos dois temas — `tokens.spec.ts`
- [x] Web: movimento reduzido respeitado (durações zeradas) — `tokens.spec.ts`, `catalog.e2e.ts`
- [x] Web: catálogo interno `/dev/ui` ausente em produção (404) — `theme.e2e.ts`
- [x] Web: nenhuma cor literal fora dos tokens — `no-raw-styles.spec.ts`
- [x] BFF: destino fixo, Origin obrigatório em escrita, allowlist de headers, erros genéricos — `proxy.spec.ts`
- [x] Segredos: `.env` ignorado pelo Git e pelo Docker; `.env.example` sem valores reais — revisão
- [x] CI: actions por SHA, permissões mínimas, auditorias de dependências configuradas — revisão
- [ ] Docker: containers não-root, read-only e sem capabilities — escrito, **não verificado** (Docker não instalado)
- [ ] CI e workflows de segurança executados com sucesso — pendente do primeiro push

### Autenticação e sessões (Etapa 4)
- [ ] Argon2id com parâmetros calibrados; rehash transparente
- [ ] Cookie `__Host-sid` HttpOnly, Secure, SameSite=Lax; token só como hash no banco
- [ ] Rotação de sessão após login, troca de senha e mudança de role
- [ ] Expiração por inatividade e absoluta; revogação no logout, reset e remoção de membership
- [ ] Rate limit e backoff no login; mensagens genéricas; tempo constante para e-mail inexistente
- [ ] Tokens de verificação e reset de uso único, com expiração
- [ ] Testes: login inválido, sessão expirada, sessão revogada, fixação de sessão

### Multi-tenancy e permissões (Etapa 4)
- [ ] RLS com ENABLE e FORCE em toda tabela com `tenant_id` (teste automático)
- [ ] `TenantTx` obrigatório nos repositórios de tenant
- [ ] Anti-escalonamento: sem autoalteração de role, sem conceder o que não tem, último owner protegido
- [ ] Teste de inventário de rotas (BFLA)
- [ ] Verificação de Origin/Sec-Fetch-Site também na API

### Módulos comerciais (Etapa 5)
- [ ] Clientes, catálogo, orçamentos, propostas: checklist geral completo
- [ ] Link público: token de 256 bits, hash, expiração, revogação, rate limit, `noindex`, resposta uniforme
- [ ] PDF: autorização antes de gerar, Typst sem rede/arquivos, semáforo e timeout

### Administração, planos e auditoria (Etapa 6)
- [ ] `platform_admins` só via CLI; sub-router e pool separados
- [ ] Auditoria append-only, separada dos logs operacionais
- [ ] Limites de plano verificados no backend
