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

- [x] API: erros problem+json sem detalhes internos — `tests/api/http.rs`
- [x] API: headers de segurança e request id — `tests/api/http.rs`
- [x] API: limite de corpo, timeout, limite de concorrência — `tests/api/http.rs` (corpo) e revisão (demais)
- [x] API: OpenAPI e `/docs` só em desenvolvimento — `tests/api/http.rs`
- [x] API: segredos de configuração redigidos no `Debug` — teste unitário
- [x] Banco: roles separadas sem BYPASSRLS; runtime não é dono das tabelas — `01-roles.sql`
- [x] Banco: contexto de tenant só dentro da transação — `tests/api/migrations.rs`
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

### Autenticação e sessões (Etapa 4, bloco 1)
- [x] Argon2id (46 MiB, 2 iterações, 1 via), no máximo 4 ao mesmo tempo; hash refeito no login se os parâmetros mudarem — `password.rs`, `tests/api/login.rs`
- [x] Senha de 12 a 128 caracteres; recusa as comuns, a marca e o e-mail — `password.rs`
- [x] Cookie `__Host-sid` HttpOnly, Secure, SameSite=Lax; token só como hash no banco — `signup.rs`, `accounts.e2e.ts`
- [x] Token novo após login e troca de senha; o de antes do login nunca vira sessão — `login.rs`, `password.rs`
- [x] Expiração por inatividade (7 dias) e absoluta (30 dias) — `login.rs`
- [x] Revogação no logout, na redefinição e na troca de senha, e por dispositivo — `login.rs`, `password.rs`, `sessions.rs`
- [x] Login ou troca que começou antes de a senha mudar é recusado — `password.rs`
- [x] Sessão de outra pessoa não pode ser encerrada (IDOR): 404 — `sessions.rs`
- [x] Limites de tentativas; mensagens iguais; hash fictício para e-mail inexistente — `login.rs`, `signup.rs`
- [x] Links de cadastro (24 h) e de senha (30 min) de uso único, sem gastar numa recusa — `signup.rs`, `password.rs`
- [x] Origin conferido também na API; `X-Forwarded-For` só aceito de rede local ou privada — `tests/api/http.rs`, `request.rs`
- [x] Toda rota declara o acesso, e um teste chama todas sem sessão — `access.rs`
- [x] Senhas, tokens, cookies e e-mails ausentes dos logs — `tests/logs.rs`
- [x] Auditoria só com inserção e IP como HMAC — `identity_schema.rs`, `signup.rs`
- [x] Senha recusada não volta para o navegador — `form.spec.ts`, `accounts.e2e.ts`
- [x] Redirecionamento após o login só para dentro do site — `redirect.spec.ts`, `accounts.e2e.ts`
- [x] Token novo ao criar empresa — `tenant_create.rs`
- [x] Token novo ao aceitar convite; perda de acesso de quem é removido — `invitation_accept.rs`, `member_changes.rs`

### Multi-tenancy e permissões (Etapa 4, blocos 2 e 3)
- [x] Tabela sem RLS reprova o teste, salvo exceção registrada com motivo — `identity_schema.rs`
- [x] RLS com ENABLE e FORCE em toda tabela com `tenant_id` — `identity_schema.rs`, `tenant_isolation.rs`
- [x] Direto no banco, como `app_user`: uma empresa não lê, altera, apaga nem insere em outra, e sem contexto nada aparece — `tenant_isolation.rs`
- [x] `TenantTx` obrigatório nas consultas de empresa, e só se abre com um vínculo conferido — `context.rs` (`compile_fail`), `tenant_context.rs`
- [x] Permissão por empresa no inventário de rotas (BFLA): toda rota × 4 funções — `access.rs`
- [x] Empresa alheia responde igual à inexistente (404) — `tenants.rs`, `tenants.e2e.ts`
- [x] Mudança de função e perda do vínculo valem na requisição seguinte — `tenants.rs`
- [x] `tenant_id` e `role` recusados no corpo; identificador interno fora das respostas — `tenant_create.rs`, `tenants.rs`
- [x] Criação, renomeação e recusa por permissão auditadas na empresa certa — `tenant_create.rs`, `tenants.rs`
- [x] Limite de empresas por Dono, também com pedidos simultâneos — `tenant_create.rs`
- [x] Lista de empresas limitada a 100 — revisão
- [x] Anti-escalonamento: sem autoalteração de role, sem conceder o que não tem, último owner protegido — `member_changes.rs`
- [x] Ação iniciada por quem perde o poder no meio do caminho é recusada — `member_changes.rs`, `invitations.rs`
- [x] Convites de uso único, ligados ao e-mail, com a mesma resposta para inventado, usado, vencido e cancelado — `invitation_accept.rs`
- [x] Link do convite ausente de respostas, logs e auditoria — `invitations.rs`, `tests/logs.rs`
- [x] Convidar responde igual com ou sem conta — `invitations.rs`
- [x] Limites de convites por hora e em aberto — `invitations.rs`
- [x] Quem tem o link lê só o próprio convite, direto no banco, e não grava nada — `tenant_isolation.rs`
- [x] Mudança de função, remoção, saída e convites auditados sem e-mail nem link — `member_changes.rs`, `invitations.rs`

### Módulos comerciais (Etapa 5)
- [x] Clientes, contatos e catálogo com RLS, e uma empresa não lê, altera, apaga nem insere nos de outra — `tenant_isolation.rs`
- [x] Um contato não pode apontar para o cliente de outra empresa, nem direto no banco — `records_schema.rs`
- [x] Cadastro de outra empresa responde igual ao inexistente (404) — `customers.rs`, `customer_contacts.rs`, `catalog.rs`, `customers.e2e.ts`
- [x] Vendas não muda o catálogo e Leitura não muda nada, em todas as rotas — `access.rs`, `customers.e2e.ts`
- [x] Auditoria com os nomes dos campos que mudaram, nunca os valores — `customer_changes.rs`, `customer_contacts.rs`, `catalog.rs`
- [x] O que se busca, como um CPF, não vai para o log — `tests/logs.rs`
- [x] Edição simultânea é percebida e não apaga a outra — `customer_changes.rs`, `catalog.rs`, `customers.e2e.ts`
- [x] Limites por empresa: 10.000 clientes, 10 contatos em cada um e 5.000 itens — `customers.rs`, `customer_contacts.rs`, `catalog.rs`
- [x] Orçamentos: RLS nas três tabelas, e nem cliente nem item de outra empresa entram — `tenant_isolation.rs`, `budgets_schema.rs`, `budgets.rs`, `budget_changes.rs`
- [x] Orçamentos: Leitura vê e não muda, em todas as rotas — `access.rs`, `budgets.rs`, `budgets.e2e.ts`
- [x] Orçamentos: totais calculados só pela API, sem ponto flutuante — `budget_preview.rs`, `budget_changes.rs`
- [x] Orçamentos: edição simultânea recusada e leitura sem mistura — `budget_changes.rs`, `budgets.e2e.ts`
- [x] Orçamentos: cópia na aba presa à conta e apagada ao sair — `tab-draft.spec.ts`, `budgets.e2e.ts`
- [x] Propostas: RLS nas duas tabelas, também no contexto do link — `tenant_isolation.rs`, `proposals_schema.rs`
- [x] Propostas: Leitura vê e não muda, e não recebe o link — `access.rs`, `proposals.rs`, `proposal_changes.rs`, `proposals.e2e.ts`
- [x] Propostas: o que foi enviado não muda, nem direto no banco — `proposals_schema.rs`, `proposal_changes.rs`
- [x] Propostas: aprovar junto com outra resposta ou outro envio tem um só resultado — `proposal_link.rs`
- [x] Link público: token de 256 bits, hash, validade, revogação, limites, `noindex` e a mesma resposta para o que não vale — `proposal_link.rs`, `hooks.server.spec.ts`, `proposals.e2e.ts`
- [x] Link público: fora de logs, auditoria, eventos e `Referer` — `tests/logs.rs`, `proposal_link.rs`, `proposals.e2e.ts`
- [ ] Link público: proxy de produção sem gravar o caminho de `/p/` nos logs de acesso (Etapa 7)
- [x] PDF: autorização antes de gerar, e nada por link que não vale ou venceu — `pdf.rs`, `proposal_link.rs`
- [x] PDF: texto digitado nunca vira código, e o gerador não alcança arquivos nem rede — `crates/documents/src/tests.rs`
- [x] PDF: dois por vez, espera de até 5 s e limites por pessoa e por IP, sem segurar conexão do banco — `shared/pdf.rs`, `pdf.rs`, `proposal_link.rs`
- [x] PDF: exportação pela empresa auditada antes de o arquivo sair; nome de arquivo sem texto digitado — `pdf.rs`
- [x] Logo: tipo pelo conteúdo, SVG e imagem gigante recusados, imagem refeita sem metadados — `tenants/logo.rs`, `tenant_logo.rs`
- [x] Logo: RLS na tabela, também no contexto do link — `tenant_isolation.rs`, `proposals_schema.rs`
- [x] Painel: só os números da própria empresa — `dashboard.rs`
- [ ] PDF e logo: bibliotecas novas conferidas por `cargo-deny`, `cargo audit` e Trivy no GitHub

### Administração, planos e auditoria (Etapa 6)
- [x] Administração: acesso só por comando, rotas, sessão e conexão ao banco separadas, e 404 para os outros — `platform_command.rs`, `platform_access.rs`, `proxy.spec.ts`
- [x] Administração: no banco, só uma lista fechada de colunas, sem cliente, valor, proposta nem senha — `platform_schema.rs`
- [x] Administração: toda ação registrada, ou não acontece — `platform_tenants.rs`, `suspension.rs`
- [ ] Administração: segundo fator, e só então tirar a recusa de `API_ENV=production` (Etapa 7)
- [x] Empresa suspensa: nenhuma rota muda nada, também direto no banco, e os links param — `suspension.rs`, `platform_schema.rs`
- [x] Auditoria append-only, separada dos logs operacionais — `identity_schema.rs`
- [x] Auditoria: só Dono e Administrador consultam, só a própria empresa — `audit.rs`, `access.rs`, `audit.e2e.ts`
- [x] Auditoria: IP, navegador e identificador de pessoa fora de qualquer resposta — `audit.rs`
- [x] Histórico do orçamento: RLS, só inserção e fora da auditoria — `budget_events.rs`, `tenant_isolation.rs`
- [ ] Auditoria: prazo de guarda (bloco 4)
- [x] Limites de plano verificados no backend, um pedido por vez em cada empresa — `plan_limits.rs`
- [x] Assinatura: RLS, e a API não escolhe o plano ao criar, não exclui nem muda o provedor — `subscriptions_schema.rs`, `tenant_isolation.rs`
- [x] Plano: todo membro vê, só o Dono troca, e a troca fica na auditoria — `subscription.rs`, `access.rs`
