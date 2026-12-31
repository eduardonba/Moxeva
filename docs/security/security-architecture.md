# Arquitetura de segurança

> Referências: OWASP Top 10:2025, OWASP ASVS 5.0.0 (nível 2 como alvo), OWASP API Security Top 10:2023 e OWASP Cheat Sheet Series.
> Este documento descreve controles implementados e planejados. **Não é uma declaração de conformidade**: nenhuma avaliação formal foi feita.

Última revisão: 2026-12-24 (Etapa 4, bloco 2: empresas e isolamento).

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

## 2. Controles implementados

### API (Rust)
| Controle | Onde | Verificação |
|---|---|---|
| Erros padronizados (RFC 9457) sem detalhes internos; erro de banco só no log; sem conexão livre, 503 em vez de 500 | `apps/api/src/shared/error.rs` | `tests/api/http.rs` (404 e 503), `tests/api/login.rs` |
| Headers: `nosniff`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY`, `Cache-Control: no-store`, CSP `default-src 'none'` fora de dev | `shared/middleware.rs` | `tests/api/http.rs` |
| Limite de corpo (1 MiB), timeout por requisição, limite global de concorrência (512), captura de panic | `shared/middleware.rs` | `tests/api/http.rs` (413) |
| Request id (UUID) propagado em resposta e logs | `shared/middleware.rs` | `tests/api/http.rs` |
| `Authorization` e `Cookie` marcados como sensíveis (não aparecem nos logs de trace) | `shared/middleware.rs` | revisão de código |
| Segredos de configuração com `Debug` redigido; suporte a `*_FILE` (Docker secrets) | `shared/config.rs` | teste unitário `secret_nao_aparece_no_debug` |
| Documentação OpenAPI (`/docs`, `/openapi.json`) só em desenvolvimento | `app.rs` | `tests/api/http.rs` |
| Sem `unsafe` (`#![forbid(unsafe_code)]` via lint do Cargo) | `Cargo.toml` | compilação |

### Contas e sessões (Etapa 4, bloco 1)
| Controle | Onde | Verificação |
|---|---|---|
| Argon2id (46 MiB, 2, 1) fora das threads que atendem requisições, no máximo 4 por vez; hash fictício para e-mail inexistente | `modules/auth/password.rs` | testes unitários, `tests/api/login.rs` |
| Sessão opaca de 256 bits, só o SHA-256 no banco; 7 dias sem uso ou 30 no total; cookie `__Host-sid` | `modules/auth/session.rs` | `login.rs`, `sessions.rs` |
| Links de uso único com finalidade, prazo e hash; pedido novo invalida o anterior; recusa não gasta o link | `modules/auth/repo.rs`, `service.rs` | `signup.rs`, `password.rs` |
| Limites por e-mail + IP, IP, conta, usuário e token, em memória, com espaço próprio para cada um; sem espaço, sai o contador com menos tentativas | `shared/rate_limit.rs` | testes unitários, `login.rs`, `signup.rs`, `password.rs` |
| Com origem `https`, o web só inicia sabendo de qual header vem o endereço do visitante (`ADDRESS_HEADER`) | `src/lib/server/client-address.ts` | `client-address.spec.ts` |
| Origin obrigatório também na API; IP do cliente só aceito de rede local ou privada; IPv6 por /64 | `shared/origin.rs`, `shared/request.rs` | `tests/api/http.rs`, testes unitários |
| Corpo com campo desconhecido recusado; mensagem do serde nunca chega ao cliente nem ao log | `shared/validation.rs` | testes unitários |
| `Secret` oculto no `Debug` e ao serializar (o `validator` copia o valor recusado para o erro) | `shared/secret.rs` | testes unitários |
| Auditoria separada dos logs, só com inserção; IP como HMAC-SHA256; e-mail digitado em conta inexistente não é gravado | `shared/audit.rs`, migration `identity` | `identity_schema.rs`, `login.rs` |
| Acesso declarado em cada rota (`x-access` no OpenAPI) | `modules/*/routes.rs` | `access.rs` |
| E-mail enviado depois da resposta, com 3 tentativas; falha registrada sem destinatário nem link | `shared/background.rs`, `shared/mail` | testes unitários |

**Limitação conhecida:** os contadores de tentativas ficam na memória de um processo. Zeram quando a API reinicia e não são compartilhados entre réplicas. Vale para uma instância; com mais de uma, os contadores precisam ir para o banco ou para um Redis.

### Empresas e permissões (Etapa 4, bloco 2)
| Controle | Onde | Verificação |
|---|---|---|
| RLS com `ENABLE` e `FORCE` em `tenants`, `tenant_memberships` e `audit_logs`; tabela nova com `tenant_id` e sem caso de isolamento reprova o teste | migration `tenants` | `tenant_isolation.rs`, `identity_schema.rs` |
| Cada transação age em nome de uma empresa, de uma pessoa ou de um link, nunca de dois: abrir um contexto apaga os outros (ADR-0018) | `modules/tenants/context.rs` | `tenant_context.rs` |
| Só se entra numa empresa com um vínculo já conferido: `TenantContext` tem campos privados, e montá-lo fora do módulo não compila | `modules/tenants/context.rs` | exemplo `compile_fail` |
| A permissão exigida faz parte do tipo da rota (`Authorized<A>`) e é lida do banco a cada requisição; mudança de função ou perda do vínculo vale na seguinte | `modules/tenants/access.rs` | `access.rs` (toda rota × 4 funções), `tenants.rs` |
| Empresa inexistente e empresa alheia têm a mesma resposta (404); 403 só para quem participa | `modules/tenants/access.rs` | `access.rs`, `tenants.rs`, `tenants.e2e.ts` |
| Recusa por falta de permissão auditada, no máximo uma vez por minuto por pessoa, empresa e permissão; quem não participa não escreve na trilha | `modules/tenants/access.rs` | `tenants.rs` |
| Token da sessão trocado ao criar uma empresa; o anterior para de valer | `modules/auth/session.rs` | `tenant_create.rs`, `tests/logs.rs` |
| Até 5 empresas por Dono, contadas com a linha da pessoa presa | `modules/tenants/service.rs`, `repo.rs` | `tenant_create.rs` |
| `app_user` só altera o nome da empresa, a função de um vínculo e as datas de aceite e cancelamento de um convite (privilégios do banco) | migrations `tenants` e `invitations` | `tenant_isolation.rs` |
| Endereço malformado (`/t/..%2Fme`) vira 404 no site, sem chamar a API | `src/params.ts` | `params.spec.ts` |

### Membros e convites (Etapa 4, bloco 3)
| Controle | Onde | Verificação |
|---|---|---|
| Ninguém muda a própria função, dá uma que não cobre nem mexe em quem tem uma maior; a regra compara permissões, e não nomes de função | `modules/members/authority.rs` | `member_changes.rs`, `invitations.rs` |
| Mudanças de membro e convite fazem fila na linha da empresa, e a função de quem pede é relida com a trava | `modules/members/service.rs`, `modules/invitations/service.rs` | `member_changes.rs`, `invitations.rs` |
| A empresa nunca fica sem Dono, nem com dois saindo juntos | `modules/members/service.rs` | `member_changes.rs` |
| Link de convite com 256 bits, guardado só como hash, por 7 dias e um uso; quem o tem lê só aquele convite | `modules/invitations/acceptance.rs`, `modules/tenants/context.rs` | `invitation_accept.rs`, `tenant_isolation.rs` |
| Convite aceito só pela conta do e-mail convidado, e token de sessão novo ao aceitar | `modules/invitations/acceptance.rs` | `invitation_accept.rs`, `members.e2e.ts` |
| Mudança para função menor, remoção e saída cancelam os convites em aberto da pessoa | `modules/members/service.rs` | `member_changes.rs` |
| Limites de convites por hora: 20 por empresa, 3 por e-mail em cada empresa e, somando as empresas, 40 por quem convida e 20 por e-mail; 50 em aberto | `shared/rate_limit.rs`, `modules/invitations/service.rs` | `invitations.rs` |
| Caracteres invisíveis recusados em nomes, que aparecem nos e-mails de convite | `shared/validation.rs` | testes unitários |

### Clientes e catálogo (Etapa 5, bloco 1)
| Controle | Onde | Verificação |
|---|---|---|
| Toda a equipe lê; clientes mudam com `customers.write` (Dono, Administrador e Vendas), e o catálogo, com `catalog.write` (Dono e Administrador) | `modules/customers/routes.rs`, `modules/catalog/routes.rs` | `access.rs`, `customers.e2e.ts` |
| Duas barreiras entre empresas: filtro na consulta e RLS; chave composta entre contato e cliente | `modules/customers`, `modules/catalog`, migration | `tenant_isolation.rs`, `records_schema.rs` |
| Dados pessoais fora dos registros: a auditoria guarda só os nomes dos campos, e a busca não vai para o log em nenhum nível | `modules/customers/service.rs`, `shared/pagination.rs` | `customer_changes.rs`, `tests/logs.rs` |
| Texto livre sem caracteres de controle; os invisíveis são recusados no nome e retirados dos campos opcionais; tudo é escrito na tela como texto, nunca como HTML | `shared/validation.rs` | testes unitários, `csp` nos cenários de ponta a ponta |
| Quem salva uma versão antiga é recusado, com a linha presa durante a comparação | `modules/customers/service.rs`, `modules/catalog/service.rs` | `customer_changes.rs`, `catalog.rs` |
| Limites de quantidade e de tamanho de cada campo, também no banco | `shared/validation.rs`, migration | `customers.rs`, `records_schema.rs` |

### Orçamentos (Etapa 5, bloco 2)
| Controle | Onde | Verificação |
|---|---|---|
| Toda a equipe lê, inclusive o histórico; só muda quem tem `budgets.write` (Dono, Administrador e Vendas) | `modules/budgets/routes.rs` | `access.rs`, `budgets.rs`, `budgets.e2e.ts` |
| Duas barreiras entre empresas, também para o cliente e o item do catálogo: consulta filtrada e RLS, com chaves compostas | `modules/budgets/repo.rs`, migration | `tenant_isolation.rs`, `budgets_schema.rs` |
| Os totais vêm só da API, em decimais exatos; o que o navegador mostra nunca é gravado | `modules/budgets/calc.rs` | `budget_preview.rs`, `budget_changes.rs` |
| O número não se repete nem volta, com pedidos simultâneos; número e autor não mudam, nem direto no banco | `budget_counters`, permissões por coluna | `budgets.rs`, `budgets_schema.rs` |
| Quem salva uma versão antiga é recusado, e quem lê durante um salvamento nunca vê metade dele | `modules/budgets/service.rs`, `modules/tenants/context.rs` | `budget_changes.rs` |
| A auditoria guarda os campos que mudaram e o total, sem o conteúdo | `modules/budgets/service.rs` | `budget_changes.rs`, `budget_history.rs` |
| O que ficou por salvar fica só na aba, só volta para a mesma conta e some ao sair; sessão e senha nunca ficam ali | `lib/utils/tab-draft.ts` | `tab-draft.spec.ts`, `budgets.e2e.ts` |

### Propostas por link (Etapa 5, bloco 3)
| Controle | Onde | Verificação |
|---|---|---|
| Toda a equipe lê; criar, enviar, copiar o link e encerrar pedem `proposals.write` (Dono, Administrador e Vendas) | `modules/proposals/routes.rs` | `access.rs`, `proposal_changes.rs`, `proposals.e2e.ts` |
| Link com 256 bits, refeito a partir de uma chave que só a API tem; no banco, o hash. Quem tem o banco sem a chave não refaz nenhum link | `shared/token.rs`, `modules/proposals/service.rs` | `proposal_changes.rs`, `proposals_schema.rs` |
| Quem tem o link só lê, marca a visita e responde a própria proposta, por políticas do banco | `modules/tenants/proposal_link.rs`, migration | `proposals_schema.rs`, `tenant_isolation.rs` |
| Documento congelado e situações finais garantidos por gatilho | migration | `proposals_schema.rs` |
| Link trocado, cancelado, substituído, malformado ou inventado: a mesma resposta. Vencido: sem valores | `modules/proposals/public.rs` | `proposal_link.rs`, `proposals.e2e.ts` |
| Resposta pública montada campo a campo, com CPF pela metade; e-mail de aviso sem texto do cliente | `modules/proposals/public.rs`, `document.rs` | `proposal_link.rs`, testes unitários |
| Até 10 respostas em 15 minutos por link, além do limite por IP | `shared/rate_limit.rs` | `proposal_link.rs` |
| Página do cliente sem cache, sem busca, sem `Referer` com o link e sem a sessão de quem abre | `src/hooks.server.ts`, `src/routes/p/[token]` | `hooks.server.spec.ts`, `proposals.e2e.ts` |

### PDF, logo e painel (Etapa 5, bloco 4)
| Controle | Onde | Verificação |
|---|---|---|
| Autorização antes de gerar; toda a equipe exporta o que pode ler; pelo link, só a própria proposta, enquanto ela mostra o documento | `modules/budgets`, `modules/proposals` | `pdf.rs`, `proposal_link.rs` |
| Texto digitado entra como dado; o gerador não alcança disco, rede nem pacotes, e a memória dele é esvaziada depois de cada PDF | `crates/documents` | `crates/documents/src/tests.rs` |
| Dois PDFs por vez, espera de até 5 s e depois 503; a vaga só volta quando a geração termina, e nenhuma conexão do banco fica presa | `shared/pdf.rs` | testes unitários, `pdf.rs`, `proposal_link.rs` |
| 20 PDFs por minuto por pessoa, 10 por IP no link, e 10 trocas de logo por hora em cada empresa | `shared/rate_limit.rs` | `pdf.rs`, `proposal_link.rs`, `tenant_logo.rs` |
| Logo conferida pelo conteúdo, aberta com limite de memória e refeita em PNG; o arquivo recebido nunca é guardado nem servido | `modules/tenants/logo.rs` | testes unitários, `tenant_logo.rs` |
| A logo e os números do painel são só da própria empresa, por consulta filtrada e RLS | `modules/tenants/repo.rs`, `modules/dashboard/repo.rs`, migration | `tenant_isolation.rs`, `proposals_schema.rs`, `dashboard.rs` |

### Auditoria consultável (Etapa 6, bloco 1)
| Controle | Onde | Verificação |
|---|---|---|
| Só quem tem `audit.read` (Dono e Administrador) consulta; a tela confere antes de pedir, e a API recusa de qualquer forma | `modules/audit/routes.rs`, `configuracoes/auditoria/+page.server.ts` | `access.rs`, `audit.rs`, `audit.e2e.ts` |
| IP, navegador e identificador do pedido não são lidos por nenhuma consulta do módulo | `modules/audit/repo.rs` | `audit.rs` |
| Duas barreiras entre empresas: consulta filtrada e RLS. Um registro de outra empresa no filtro recebe a mesma resposta de um inventado | `modules/audit/repo.rs`, migration | `audit.rs`, `tenant_isolation.rs` |
| A pessoa é escolhida por um registro que ela fez: o identificador dela não sai em resposta nem endereço | `modules/audit/dto.rs` | `audit.rs` |
| O que está gravado passa por uma lista de campos conhecidos antes de sair; o resto é ignorado | `modules/audit/dto.rs` | `audit.rs` |
| Ações numa lista fechada: uma ação sem frase não compila no site | `shared/audit/action.rs`, `lib/features/audit/audit.ts` | `pnpm run check`, `audit.spec.ts` |
| O histórico do orçamento não muda, nem direto no banco, e só sai com o orçamento | migration `audit` | `budget_events.rs` |
| Nome com marcação aparece como texto | `lib/features/audit/AuditList.svelte` | `auditoria/page.svelte.spec.ts` |

### Planos e limites (Etapa 6, bloco 2)
| Controle | Onde | Verificação |
|---|---|---|
| Os limites são conferidos só na API, num lugar só, na transação que grava | `modules/billing/limits.rs` | `plan_limits.rs` |
| Pedidos simultâneos passam um por vez, com a assinatura da empresa travada; a contagem vem depois da trava, em outra consulta | `modules/billing/limits.rs`, `repo.rs` | `plan_limits.rs` |
| Só o Dono troca o plano (`billing.manage`); a troca e a auditoria são gravadas juntas, ou nenhuma | `modules/billing/routes.rs`, `service.rs` | `access.rs`, `subscription.rs` |
| Quem aceita um convite sem vaga não recebe o plano nem os números da empresa | `shared/error.rs` (`NoSeat`) | `plan_limits.rs` |
| Toda empresa nasce com assinatura, por gatilho; a API não escolhe o plano ao criar, não exclui e não muda o provedor; os planos são só leitura | migration `subscriptions` | `subscriptions_schema.rs` |
| A migration para e desfaz tudo se não enxergar as empresas ou se alguma ficar sem assinatura | migration `subscriptions` | `subscriptions_schema.rs` |

### Administração do Moxeva e suspensão (Etapa 6, bloco 3)
| Controle | Onde | Verificação |
|---|---|---|
| O acesso só é dado e tirado por um comando no servidor; nenhuma rota concede | `modules/platform/command.rs`, migration `platform` | `platform_command.rs`, `platform_access.rs` |
| Quem não administra recebe sempre 404, o mesmo de um endereço que não existe, na API e no site, com qualquer método e também além do limite de pedidos | `modules/platform/access.rs`, `lib/server/auth/admin.ts`, `src/hooks.ts`, `src/hooks.server.ts` | `platform_access.rs`, `hooks.spec.ts`, `hooks.server.spec.ts`, `platform.e2e.ts` |
| Sessão à parte, aberta com a senha: 30 minutos sem uso, 8 horas no total. Só vale com a sessão comum que a abriu, e some com ela ou com o acesso, no banco | `modules/platform/session.rs`, migration | `platform_access.rs`, `platform_schema.rs` |
| Cookie próprio, `HttpOnly`, `Secure` e `SameSite=Strict`. Só o cliente de `/admin`, no servidor do site, o envia | `lib/server/auth/cookie.ts`, `lib/server/api/client.ts` | `cookie.spec.ts`, `client.spec.ts`, `platform.e2e.ts` |
| O proxy do navegador recusa a administração, com o caminho escrito de qualquer jeito, e não repassa o cookie dela | `lib/server/api/proxy.ts` | `proxy.spec.ts`, `platform.e2e.ts` |
| Conexão própria ao banco, com a role `app_admin`, que só alcança uma lista fechada de colunas | migration, `modules/platform/repo.rs` | `platform_schema.rs` |
| Cinco senhas erradas em 15 minutos bloqueiam a entrada da pessoa | `shared/rate_limit.rs` | `platform_access.rs` |
| Toda ação é registrada na mesma transação, inclusive abrir a página de uma empresa: sem registro, não acontece | `modules/platform/service.rs` | `platform_tenants.rs`, `suspension.rs` |
| A empresa vê "Moxeva" na auditoria, sem o nome de quem fez, e não vê o motivo de um pedido judicial | `shared/audit`, `modules/tenants/context.rs`, migration | `platform_tenants.rs`, `suspension.rs`, `platform_schema.rs` |
| **Não funciona em produção:** a API se recusa a iniciar com `ADMIN_DATABASE_URL` e `API_ENV=production`, até existir o segundo fator | `shared/config.rs` | testes unitários |
| Empresa suspensa não muda nada: recusada pelo método, no ponto que confere a permissão, e de novo por gatilho no banco | `modules/tenants/access.rs`, migration | `suspension.rs`, `platform_schema.rs` |
| Os links de propostas de uma suspensa respondem como um inventado, e um convite não diz por que não dá para entrar | `modules/tenants/proposal_link.rs`, `modules/invitations/acceptance.rs` | `suspension.rs`, `platform.e2e.ts` |

### Banco
| Controle | Onde | Verificação |
|---|---|---|
| Roles separadas: `app_owner` (migrations), `app_user` (runtime), `app_admin` (admin); todas `NOSUPERUSER NOBYPASSRLS` | `database/init/01-roles.sql` | revisão; execução local |
| `REVOKE ALL ON SCHEMA public FROM PUBLIC` | `01-roles.sql` | revisão |
| Contexto de tenant só por transação (`set_config(..., true)`), `app_current_tenant()` falha fechado (NULL sem contexto) | migration `foundation` | `tests/api/migrations.rs` |
| `CREATEDB` só em dev/CI (`02-dev-only.sql`) | `database/init` | revisão |

### Frontend / BFF (SvelteKit)
| Controle | Onde | Verificação |
|---|---|---|
| CSP com nonce: `script-src` e `style-src` sem `unsafe-inline` nem `unsafe-eval`; só `style-src-attr 'unsafe-inline'` (atributos `style` de bits-ui, LayerChart, svelte-sonner e do SvelteKit, ADR-0016); `frame-ancestors 'none'`, `object-src 'none'` | `apps/web/vite.config.ts` | e2e `home.e2e.ts` (diretivas), `csp.e2e.ts` e `catalog.e2e.ts` (nenhuma violação na home e no catálogo com diálogo, lista e toast abertos) |
| Tema por cookie `moxeva-theme` (`light`/`dark`/`system`, valores fora da lista viram `system`), aplicado no servidor sem script inline | `src/lib/theme/theme.ts`, `src/hooks.server.ts` | `theme.spec.ts`, `theme.e2e.ts` |
| Catálogo `/dev/ui` só em dev ou com `UI_CATALOG=enabled`; 404 no build de produção | `src/routes/dev/ui/+layout.server.ts` | `catalog.spec.ts`, `theme.e2e.ts` |
| `nosniff`, `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy`, `COOP` | `src/hooks.server.ts` | e2e |
| Proxy `/api/*`: host de destino fixo, só GET/POST/PUT/PATCH/DELETE, Origin obrigatório em métodos que alteram dados, allowlist de headers, sem `Location`/`Server` vazando, 502/504 genéricos | `src/lib/server/api/proxy.ts` | `proxy.spec.ts` (9 testes) |
| Cookie de sessão lido só no servidor; `Referrer-Policy: strict-origin` nas páginas com token; páginas com sessão `private, no-store`; `voltar` só aceita caminho do próprio site | `src/lib/server/auth/*`, `src/hooks.server.ts`, `src/lib/utils/redirect.ts` | `cookie.spec.ts`, `session.spec.ts`, `hooks.server.spec.ts`, `redirect.spec.ts`, `accounts.e2e.ts` |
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
| 6 — Auditoria | Política de retenção (bloco 4) |
| 7 — Produção | Logs de acesso do proxy sem o caminho de `/p/`, que contém o link da proposta; TLS e HSTS no Caddy, Docker secrets, imagens por digest, backups com teste de restauração, OWASP ZAP contra o ambiente de homologação |

## 4. Princípios

1. **O servidor decide.** Validação, autorização e tenant são verificados na API; o frontend só melhora a experiência.
2. **Falhar fechado.** Sem contexto de tenant, nenhuma linha; sem Origin válido, nenhuma escrita; erro inesperado, resposta genérica.
3. **Defesa em profundidade.** Cada ameaça crítica tem pelo menos duas barreiras independentes.
4. **Menor privilégio.** Roles de banco, containers, tokens do CI e permissões de usuário com o mínimo necessário.
5. **Nada sensível em logs.** Senhas, cookies, tokens, segredos e documentos pessoais nunca são registrados.
