# Etapa 4, bloco 2 — Empresas e isolamento: plano de implementação

**Objetivo:** criar empresas, alternar entre elas e trabalhar dentro de uma, com a garantia testada de que nenhuma empresa vê ou altera dados de outra.

**Arquitetura:** o PostgreSQL isola as empresas com RLS, por uma variável que só vale dentro da transação. No Rust, o único caminho até essa transação passa pela verificação do vínculo, e a permissão exigida faz parte do tipo de cada rota. O SvelteKit lê a empresa do endereço (`/t/{slug}`) e só mostra ou esconde; quem decide é a API.

**Stack:** a do bloco 1. Nenhuma biblioteca nova é baixada (ver Restrições globais).

**Especificação:** [etapa-4-seguranca-e-autenticacao.md](../specs/etapa-4-seguranca-e-autenticacao.md), seções 4.2, 4.5, 5, 6, 7.4, 7.6, 7.8, 8, 9 e 10 (**bloco 2**). ADRs: 0008 e 0018.

## Restrições globais

- Valem as restrições do [plano do bloco 1](etapa-4-bloco-1-plano.md#restrições-globais): SQL só por macros em `src/`, sem `unwrap` fora de testes, textos em português, só tokens de estilo do projeto.
- `unicode-normalization 0.1` vira dependência direta da API. Já está na árvore do projeto, trazida pelo SQLx.
- `tenant_id` nunca aparece no corpo, na resposta nem no endereço. Fora do banco, a empresa é o `slug`.
- Funções: `owner`, `admin`, `sales`, `viewer`. Permissões: `tenant.update`, `members.read`, `members.manage`, `owners.manage`.
- Conferir sessão, vínculo e permissões custa no máximo **2 consultas** por requisição, fora a abertura da transação.
- Páginas públicas abaixo de 100 KB de JavaScript inicial (gzip).
- **Uma suíte por vez.** O disco desta máquina é o gargalo: cada tarefa roda só o próprio módulo (`.\scripts\api.ps1 test --test api <módulo>::`), e a suíte completa roda nas Tarefas 5, 9 e 11.
- Depois de mudar consulta ou migration: `api.ps1 migrate` e `api.ps1 prepare`.
- Commits: um por tarefa, na `main`, sem push.

## Diferenças em relação à especificação

- **O contexto de token (`app.token_hash`, `TokenTx`) fica no bloco 3**, junto com `tenant_invitations`, a única tabela que o usa.
- **`UPDATE` e `DELETE` em `tenant_memberships` só são concedidos no bloco 3**, quando houver código que muda membros. Até lá, nem um erro nosso consegue alterar um vínculo.
- **Só `name` pode ser alterado em `tenants`** (privilégio por coluna). A regra "o endereço não muda" passa a ser do banco.
- **`changes` começa a ser preenchida agora**, e não no bloco 3: renomear já é uma mudança para descrever.
- **Tentativa em empresa alheia (404) vai para o log operacional, não para a auditoria.** Quem não é da empresa não deve conseguir escrever na trilha dela. A falta de permissão (403) é auditada, no máximo uma vez por minuto por pessoa, empresa e permissão, para não inundar a trilha.
- **`/v1/me` e a lista de empresas mostram até 100**, em ordem alfabética, como já acontece com os dispositivos.

## Foco da revisão

1. **Duas abas criando a 5ª empresa ao mesmo tempo:** a pessoa termina com 5, nunca 6. Tarefa 4.
2. **Nome que não vira endereço** (`日本`, `!!!`, `É`, 80 letras): a empresa é criada com um endereço válido. Tarefa 4.
3. **Última empresa que a pessoa não acessa mais:** entrar leva a outro lugar, e não a um 404. Tarefas 5 e 6.
4. **Endereço malformado** (`/t/..%2Fme`, `/t/ATELIE`): 404, e nenhuma outra rota da API é chamada. Tarefa 8.
5. **Quem não tem permissão abre `/t/x/configuracoes` pelo endereço ou envia o formulário:** 403 nos dois casos. Tarefa 9.

## Contrato de erros

Acrescenta ao do bloco 1:

| Status | `type` | Quando |
|---|---|---|
| 403 | `forbidden` | Participa da empresa, mas a função não permite |
| 404 | `not-found` | Empresa inexistente ou de que a pessoa não participa: sempre o mesmo corpo |
| 409 | `tenant-limit` | Já é Dono de 5 empresas |

---

### Task 1: Tabelas de empresa e isolamento no banco

**Files:**
- Create: `database/migrations/20261223000001_tenants.up.sql` e `.down.sql`
- Create: `apps/api/tests/api/tenant_isolation.rs`
- Modify: `apps/api/tests/api/main.rs`, `apps/api/tests/api/common/mod.rs`, `apps/api/tests/api/identity_schema.rs`

**Interfaces:**
- Produces:
  - Função SQL `app_current_user_id() -> uuid` (nula sem contexto), irmã de `app_current_tenant()`
  - `common::TestTenant { id: Uuid, slug: String }`
  - `TestDb::tenant(&self, owner: Uuid) -> TestTenant`: empresa com nome e endereço únicos e a pessoa como `owner`
  - `TestDb::join(&self, &TestTenant, user: Uuid, role: &str)`
  - `TestDb::context(&self, tenant: Option<Uuid>, user: Option<Uuid>) -> Transaction`: transação de `app_user` com essas variáveis

- [ ] **Step 1: Testes que falham** em `tenant_isolation.rs`

| Teste | Verificação |
|---|---|
| `toda_tabela_de_empresa_tem_caso_de_isolamento` | As tabelas do banco com coluna `tenant_id`, mais `tenants`, são exatamente as da lista `CASES` deste arquivo. Tabela nova sem caso de teste falha aqui |
| `empresa_nao_le_dados_de_outra` | Para cada item de `CASES`: linha criada em B não aparece no contexto de A, e aparece no de B |
| `empresa_nao_insere_em_outra` | Para cada item: `INSERT` com o id de B no contexto de A falha com `42501` |
| `empresa_nao_altera_nem_apaga_dados_de_outra` | Para cada item: `UPDATE` e `DELETE` das linhas de B, no contexto de A, afetam 0 linhas ou falham com `42501`; depois, a linha de B está igual |
| `sem_contexto_nada_aparece` | Para cada item: 0 linhas |
| `contexto_de_pessoa_mostra_so_os_proprios_vinculos` | Ana em A e B, Bia em B: no contexto da Ana, 2 empresas e 2 vínculos, nenhum da Bia |
| `contexto_de_pessoa_nao_escreve` | `INSERT` em `tenants` e em `tenant_memberships` falha com `42501`; `UPDATE tenants` afeta 0 linhas |
| `endereco_da_empresa_nao_muda` | `UPDATE tenants SET slug` como `app_user` falha com `42501`, mesmo no contexto dela |
| `endereco_segue_o_formato` | `ab`, `Ab-c`, `a--b`, `-abc`, `abc-` e 51 letras falham com `23514` |
| `pessoa_tem_um_vinculo_por_empresa` | Segundo `INSERT` do mesmo par falha com `23505` |
| `apagar_empresa_limpa_a_ultima_usada` | Como `owner`, no contexto dela, `DELETE` da empresa deixa `users.last_tenant_id` nulo e apaga os vínculos |
| `catalogo_so_pode_ser_lido` | `INSERT`, `UPDATE` e `DELETE` em `roles`, `permissions` e `role_permissions` falham com `42501` |

Em `identity_schema.rs`, a lista de `tabela_sem_rls_precisa_estar_na_lista` passa a ser `["auth_tokens", "permissions", "role_permissions", "roles", "user_sessions", "users"]`.

- [ ] **Step 2: Rodar e ver falhar.** `.\scripts\api.ps1 test --test api tenant_isolation::` → `relation "tenants" does not exist`.

- [ ] **Step 3: Escrever a migration**

```sql
CREATE TABLE roles (key text PRIMARY KEY, name text NOT NULL);
CREATE TABLE permissions (key text PRIMARY KEY, description text NOT NULL);
CREATE TABLE role_permissions (
  role_key text NOT NULL REFERENCES roles,
  permission_key text NOT NULL REFERENCES permissions,
  PRIMARY KEY (role_key, permission_key)
);
INSERT INTO roles VALUES
  ('owner', 'Dono'), ('admin', 'Administrador'), ('sales', 'Vendas'), ('viewer', 'Leitura');
INSERT INTO permissions VALUES
  ('tenant.update', 'Renomear a empresa'),
  ('members.read', 'Ver membros e convites'),
  ('members.manage', 'Convidar, mudar função e remover'),
  ('owners.manage', 'Promover, rebaixar ou remover um Dono');
INSERT INTO role_permissions VALUES
  ('owner', 'tenant.update'), ('owner', 'members.read'),
  ('owner', 'members.manage'), ('owner', 'owners.manage'),
  ('admin', 'tenant.update'), ('admin', 'members.read'), ('admin', 'members.manage');

CREATE TABLE tenants (
  id uuid PRIMARY KEY,
  slug text NOT NULL UNIQUE
    CHECK (char_length(slug) BETWEEN 3 AND 50 AND slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE tenant_memberships (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  user_id uuid NOT NULL REFERENCES users ON DELETE CASCADE,
  role_key text NOT NULL REFERENCES roles,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, user_id)
);
CREATE INDEX tenant_memberships_user_idx ON tenant_memberships (user_id);
-- Gatilhos de updated_at nas duas, como em users.

ALTER TABLE users ADD COLUMN last_tenant_id uuid REFERENCES tenants ON DELETE SET NULL;
CREATE INDEX users_last_tenant_idx ON users (last_tenant_id) WHERE last_tenant_id IS NOT NULL;

CREATE FUNCTION app_current_user_id() RETURNS uuid LANGUAGE sql STABLE
  AS $$ SELECT NULLIF(current_setting('app.user_id', true), '')::uuid $$;

ALTER TABLE tenants ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenants FORCE ROW LEVEL SECURITY;
ALTER TABLE tenant_memberships ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_memberships FORCE ROW LEVEL SECURITY;

CREATE POLICY tenants_active ON tenants TO app_user
  USING (id = (SELECT app_current_tenant()))
  WITH CHECK (id = (SELECT app_current_tenant()));
CREATE POLICY tenants_mine ON tenants FOR SELECT TO app_user
  USING (id IN (SELECT tenant_id FROM tenant_memberships
                WHERE user_id = (SELECT app_current_user_id())));
CREATE POLICY memberships_active ON tenant_memberships TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY memberships_mine ON tenant_memberships FOR SELECT TO app_user
  USING (user_id = (SELECT app_current_user_id()));

GRANT SELECT ON roles, permissions, role_permissions TO app_user;
GRANT SELECT, INSERT, UPDATE (name) ON tenants TO app_user;
GRANT SELECT, INSERT ON tenant_memberships TO app_user;
```

- [ ] **Step 4: Rodar e ver passar** `tenant_isolation::`, `identity_schema::` e `migrations::`. Depois, `api.ps1 migrate` no banco de desenvolvimento.
- [ ] **Step 5: Commit** `feat(db): empresas com isolamento por RLS`

---

### Task 2: Contextos no Rust e auditoria por empresa

**Files:**
- Create: `apps/api/src/modules/tenants/{mod.rs,context.rs,role.rs}`
- Modify: `apps/api/src/modules/mod.rs`, `apps/api/src/shared/audit.rs` e quem chama `audit::record`
- Test: `apps/api/tests/api/tenant_context.rs`

**Interfaces:**
- Produces:
  - `Role::{Owner, Admin, Sales, Viewer}` e `Permission::{TenantUpdate, MembersRead, MembersManage, OwnersManage}`, com `ALL`, `key() -> &'static str`, `parse(&str) -> Option<Self>`, `Serialize` e `ToSchema` pela chave
  - `UserTx::begin(&PgPool, user_id: Uuid) -> Result<UserTx, AppError>`
  - `UserTx::membership(&mut self, slug: &str) -> Result<Option<Membership>, AppError>`: vínculo, função e permissões numa consulta só
  - `Membership { slug: String, name: String, role: Role, permissions: Vec<Permission> }` e `Membership::context(&self) -> &TenantContext`
  - `TenantContext { tenant_id, user_id }`, com campos privados. Fora de `modules::tenants`, só se obtém um por `Membership::context`
  - `TenantTx::begin(&PgPool, &TenantContext) -> Result<TenantTx, AppError>`; `UserTx::enter(self, &TenantContext) -> Result<TenantTx, AppError>`, na mesma transação
  - Nos dois: `conn(&mut self) -> &mut PgConnection` e `commit(self)`. Em `TenantTx`, também `tenant_id()` e `user_id()`
  - `AuditEvent` ganha `changes: Option<serde_json::Value>` e deixa de ser `Copy`

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `vinculo_so_existe_para_quem_participa` | `membership` devolve função e permissões para quem participa, e nada para outra pessoa ou endereço inventado |
| `abrir_um_contexto_limpa_o_outro` | Depois de `UserTx::enter`, `app_current_user_id()` é nulo; a pessoa está em A e B, e só os vínculos de A aparecem |
| `contexto_nao_sobrevive_a_transacao` | Pool de 1 conexão: depois de `commit` e de um abandono sem `commit`, as duas funções devolvem nulo |
| `auditoria_recebe_a_empresa_da_transacao` | `audit::record` em `TenantTx` grava o `tenant_id` dela; fora de um contexto grava nulo |
| `empresa_le_so_a_propria_auditoria` | Evento de B não aparece em `TenantTx` de A |
| `catalogo_bate_com_o_codigo` | `Role::ALL` e `Permission::ALL` são iguais às chaves das tabelas, e `role_permissions` é igual à matriz da seção 5 da especificação, escrita por extenso no teste |

Em `context.rs`, um exemplo `compile_fail,E0451` na documentação de `TenantContext` prova que outro módulo não consegue montá-lo.

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** As duas variáveis são definidas numa só consulta: `SELECT set_config('app.tenant_id', $1, true), set_config('app.user_id', $2, true)`, com texto vazio na que não vale. O `INSERT` da auditoria usa `app_current_tenant()` como valor de `tenant_id`: não há parâmetro para alguém passar errado. `changes` entra com `$n::text::jsonb`, porque o SQLx está sem o recurso `json`. Permissão que o código não conhece é ignorada; função desconhecida é erro interno.
- [ ] **Step 4: Rodar e ver passar** `tenant_context::`, `login::`, `sessions::` e `password::`.
- [ ] **Step 5: Commit** `feat(api): contextos de empresa e de pessoa`

---

### Task 3: Permissão no tipo da rota, com ver e renomear a empresa

**Files:**
- Create: `apps/api/src/modules/tenants/{access.rs,repo.rs,routes.rs,dto.rs}`
- Modify: `shared/error.rs`, `shared/rate_limit.rs`, `shared/validation.rs`, `openapi.rs`, `tests/api/access.rs`, `tests/api/common/app.rs`
- Test: `apps/api/tests/api/tenants.rs`

**Interfaces:**
- Consumes: `UserTx`, `TenantTx`, `Membership`, `Role`, `Permission` (Tarefa 2)
- Produces:
  - `trait Access { const PERMISSION: Option<Permission>; }`, com os marcadores `Member` (nenhuma) e `TenantUpdate`
  - `Authorized<A: Access> { session: CurrentSession, membership: Membership }`, extrator; `begin(&self, &PgPool) -> Result<TenantTx, AppError>`
  - `GET /v1/t/{slug}` (`Authorized<Member>`) → `TenantDetails { slug, name, role, permissions }`
  - `PATCH /v1/t/{slug} {name}` (`Authorized<TenantUpdate>`) → `TenantDetails`
  - `validation::tenant_name`; ela e `person_name` passam a usar a mesma regra, com mensagens próprias
  - `AppError::Forbidden` (403, `forbidden`)
  - `x-access` aceita `public`, `session`, `member` ou a chave de uma permissão
  - `TestApp::member(&self, role: &str) -> (String, TestTenant)`: sessão de uma pessoa nova com essa função

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `membro_ve_empresa_funcao_e_permissoes` | Para as 4 funções, `permissions` é a linha da matriz |
| `quem_nao_participa_recebe_o_mesmo_que_empresa_inexistente` | `fingerprint()` igual nos dois casos; 404 `not-found` |
| `endereco_estranho_da_404` | `ATELIE`, `a%20b`, `%F0%9F%98%80` e 300 letras |
| `resposta_nao_tem_identificador_interno` | O texto da resposta não contém o `id` da empresa nem `tenant_id` |
| `abrir_a_empresa_grava_a_ultima_usada` | `last_tenant_id` muda; na segunda chamada, `users.updated_at` continua igual |
| `perder_o_vinculo_vale_na_requisicao_seguinte` | Apagado o vínculo como `owner`, a mesma sessão recebe 404 |
| `mudar_de_funcao_vale_na_requisicao_seguinte` | De `admin` para `viewer`, `permissions` passa a ser vazia e renomear dá 403 |
| `renomear_muda_o_nome_e_nao_o_endereco` | 200; o endereço antigo continua abrindo |
| `nome_invalido_e_recusado` | vazio → `required`; 81 → `too_long`; `www.x.com`, `http://x` e `a\u0007b` → `invalid_characters` |
| `renomear_e_auditado_com_antes_e_depois` | `changes = {"name": {"from": "…", "to": "…"}}`; com o mesmo nome, 200 e nenhum evento |
| `funcao_sem_permissao_nao_renomeia` | `sales` e `viewer` → 403; o nome não muda; há **um** `access.denied` depois de duas tentativas seguidas |
| `abas_em_empresas_diferentes_gravam_cada_uma_na_sua` | Mesma pessoa e mesma sessão, `PATCH` simultâneo em A e B: cada nome na sua |

Em `access.rs`, `rota_com_sessao_recusa_quem_nao_entrou` passa a cobrir tudo que não é `public`, e entram:

| Teste | Verificação |
|---|---|
| `rota_de_empresa_recusa_quem_nao_participa` | Toda rota `member` ou com permissão, chamada por pessoa de outra empresa → 404 |
| `rota_de_empresa_segue_a_matriz` | Toda rota × 4 funções: 403 `forbidden` exatamente quando falta a permissão declarada; nos outros casos, nem 401 nem 403 |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** O extrator lê `slug` com `RawPathParams`, para servir também às rotas com `{id}`. A recusa grava `access.denied` com `changes = {"permission": "…"}` num `TenantTx` próprio, contida pelo limite `ACCESS_DENIED` (1 por minuto, por pessoa, empresa e permissão); se a gravação falhar, a resposta continua 403 e o erro vai para o log. O 404 gera um `tracing::warn` com o id da pessoa, sem o endereço digitado. O nome anterior sai do próprio `UPDATE … WHERE name <> $2 RETURNING old.name` (PostgreSQL 18), e não da leitura feita antes: com duas pessoas renomeando ao mesmo tempo, a auditoria continua certa.
- [ ] **Step 4: Rodar e ver passar** `tenants::` e `access::`.
- [ ] **Step 5: Commit** `feat(api): acesso por empresa e permissão, e renomeação`

---

### Task 4: Criar empresa

**Files:**
- Create: `apps/api/src/modules/tenants/{slug.rs,service.rs}`
- Modify: `modules/tenants/{routes.rs,repo.rs,dto.rs}`, `modules/auth/session.rs`, `shared/error.rs`, `apps/api/Cargo.toml`
- Test: `apps/api/tests/api/tenants.rs` e testes unitários em `slug.rs`

**Interfaces:**
- Produces:
  - `POST /v1/tenants {name}` → 201 `TenantSummary { slug, name, role }` e cookie novo
  - `slug::base(name: &str) -> String` (vazio se não sobrar nada) e `slug::with_suffix(base: &str) -> Result<String, AppError>`
  - `session::rotate(&mut PgConnection, session_id: Uuid) -> Result<Token, AppError>`: troca só o hash; datas e id ficam
  - `AppError::TenantLimit` (409, `tenant-limit`)
- Consumes: `UserTx::enter`, `validation::tenant_name` (Tarefas 2 e 3)

- [ ] **Step 1: Testes que falham**

Unitários em `slug.rs`: `Ateliê Lume` → `atelie-lume`; `  João & Maria - Ltda. ` → `joao-maria-ltda`; `ÇÃO 100%` → `cao-100`; `Café–Bar` (traço longo) → `cafe-bar`; `日本` e `!!!` → vazio; 80 letras → 45, sem terminar em hífen. `with_suffix("")` → `empresa-xxxx`; todo resultado cabe em 50 e casa com o formato do banco.

| Teste | Verificação |
|---|---|
| `criar_empresa_torna_a_pessoa_dona` | 201; `GET /v1/t/{slug}` com a sessão nova mostra `owner` e as 4 permissões |
| `endereco_repetido_ou_reservado_ganha_sufixo` | Segunda `Ateliê Lume` → `atelie-lume-` e 4 caracteres; `Admin` e `Moxeva` nunca ficam sem sufixo |
| `nome_sem_letras_latinas_e_aceito` | `日本` e `É` criam empresa com endereço válido |
| `token_antigo_para_de_valer` | Cookie anterior → 401; o novo → 200; a sessão tem o mesmo `id` e os mesmos vencimentos |
| `sexta_empresa_e_recusada` | 409 `tenant-limit`; empresas em que é `admin` não contam |
| `duas_criacoes_simultaneas_respeitam_o_limite` | Com 4, duas ao mesmo tempo (`tokio::join!`) → um 201 e um 409 |
| `corpo_com_campo_a_mais_e_recusado` | `{"name":"X","tenant_id":"…"}` e `{"name":"X","role":"owner"}` → 422, e nenhuma empresa é criada |
| `criacao_e_auditada` | `tenant.created` com o `tenant_id` da empresa e a pessoa como autora |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar**, tudo numa transação: `UserTx` → `SELECT … FROM users … FOR NO KEY UPDATE` (faz as duas abas esperarem uma pela outra, sem segurar um login da mesma pessoa, como o `FOR UPDATE` faria) → contar os vínculos `owner` → gerar o id → `enter` → `INSERT INTO tenants … ON CONFLICT (slug) DO NOTHING`, com novo sufixo se nada for inserido, até 5 vezes (depois, erro interno) → vínculo → auditoria → `session::rotate`.
  - Endereço: decompor (NFD), descartar os acentos, minúsculas; tudo que não for letra ou número ASCII vira um hífen só; cortar em 45. Com menos de 3 caracteres, reservado ou já usado, ganha sufixo de 4 caracteres `[a-z0-9]`.
  - Reservados: `admin`, `ajuda`, `api`, `app`, `conta`, `empresa`, `empresas`, `moxeva`, `seguranca`, `sistema`, `suporte`.
- [ ] **Step 4: Rodar e ver passar** `tenants::` e os unitários (`api.ps1 test --lib slug`).
- [ ] **Step 5: Commit** `feat(api): criação de empresas`

---

### Task 5: Empresas em `/v1/me` e contrato

**Files:**
- Modify: `modules/users/{dto.rs,routes.rs}`, `modules/tenants/repo.rs`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`, `tests/logs.rs`
- Test: `tests/api/tenants.rs`

**Interfaces:**
- Produces:
  - `GET /v1/me` → `Account { id, name, email, tenants: Vec<TenantSummary>, last_tenant: Option<String> }`. As outras rotas continuam com `Me`

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `me_lista_so_as_proprias_empresas` | Ordem alfabética sem diferenciar maiúsculas; nada de empresa alheia |
| `me_mostra_a_ultima_empresa_aberta` | Depois de abrir B, `last_tenant` é o endereço de B |
| `ultima_empresa_some_quando_o_vinculo_acaba` | `last_tenant` vira nulo |
| `me_sem_empresas_devolve_lista_vazia` | `tenants: []` e `last_tenant: null` |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** Regerar `openapi.json` (`api.ps1 openapi`) e os tipos (`pnpm --filter web api:types`). `logs.rs` passa a criar e renomear uma empresa e a procurar também o token trocado nos logs.
- [ ] **Step 4: Suíte completa da API e `api.ps1 check`**, sem falhas nem avisos.
- [ ] **Step 5: Commit** `feat(api): empresas da pessoa em /v1/me`

---

### Task 6: Web — para onde ir e novos erros

**Files:**
- Create: `apps/web/src/lib/features/tenants/{home.ts,home.spec.ts,roles.ts}`
- Modify: `lib/server/auth/session.ts` (`Me` → `Account`), `lib/utils/redirect.ts`, `lib/server/api/problem.ts`, `routes/+error.svelte`, `routes/(auth)/{entrar,cadastro,cadastro/confirmar}/+page.server.ts` e os testes de cada um

**Interfaces:**
- Produces:
  - `homePath(account: Pick<Account, 'tenants' | 'last_tenant'>): string`
  - `homeAfterSignIn(event): Promise<string>`: relê a sessão com o cookie recém-recebido; se a API falhar, `/empresas`
  - `safeRedirect(raw, fallback: string)`: `fallback` passa a ser obrigatório
  - `ROLE_LABEL: Record<Role, string>`: Dono, Administrador, Vendas, Leitura

- [ ] **Step 1: Testes que falham**
  - `homePath`: última → `/t/x`; sem última e uma só → `/t/x`; duas ou mais → `/empresas`; nenhuma → `/empresas/nova`; última fora da lista → ignora.
  - `readProblem`: 403 `forbidden` → "Sua função nesta empresa não permite fazer isso."; 409 `tenant-limit` → "Você já é Dono de 5 empresas, o máximo por enquanto."
  - `failLoad`: 404 → `error(404)`; 403 → `error(403)`; outros continuam 503.
  - Página de erro 403: título "Você não tem acesso a esta página", com o botão para a página inicial e sem "Tentar de novo".
- [ ] **Step 2: Rodar e ver falhar.** `node node_modules/vitest/vitest.mjs --run --project server`
- [ ] **Step 3: Implementar.** `voltar=` continua vencendo quando é um caminho interno válido.
- [ ] **Step 4: Rodar e ver passar**, mais `svelte-check`.
- [ ] **Step 5: Commit** `feat(web): destino depois de entrar e erros de acesso`

---

### Task 7: Web — suas empresas e criar empresa

**Files:**
- Create: `lib/features/account/AccountShell.svelte` (cabeçalho e área central, extraídos de `conta/+layout.svelte`), `lib/schemas/tenant.ts`, `routes/(app)/empresas/{+layout.svelte,+page.svelte}`, `routes/(app)/empresas/nova/{+page.svelte,+page.server.ts}` e os testes de componente
- Modify: `routes/(app)/conta/+layout.svelte`

**Interfaces:**
- Consumes: `Account`, `ROLE_LABEL` (Tarefa 6); `relaySessionCookie`, `applyProblem`, `apiForm`
- Produces: `tenantSchema` (`name`: obrigatório, até 80), usado também na Tarefa 9

- [ ] **Step 1: Testes que falham**
  - `/empresas`: cada empresa é um link para `/t/{slug}` com nome e função; botão "Criar empresa"; sem empresas, `EmptyState` com a mesma ação.
  - `/empresas/nova`: campo "Nome da empresa" com `autocomplete="organization"`; vazio → erro e foco no campo; 409 → aviso no topo e o nome digitado continua lá; botão em carregamento durante o envio.
  - `/conta`: abas e cabeçalho iguais aos de antes.
- [ ] **Step 2: Rodar e ver falhar.** `--project client --no-file-parallelism`
- [ ] **Step 3: Implementar.** Criar repassa o cookie novo e leva a `/t/{slug}`.
- [ ] **Step 4: Rodar e ver passar.**
- [ ] **Step 5: Commit** `feat(web): lista e criação de empresas`

---

### Task 8: Web — área da empresa

**Files:**
- Create: `src/params.ts`, `routes/(app)/t/[slug=slug]/{+layout.server.ts,+layout.svelte,+page.svelte}`, `lib/features/tenants/{TenantSwitcher.svelte,nav.ts}` e os testes
- Modify: `routes/+page.svelte`, `routes/+page.server.ts`

**Interfaces:**
- Consumes: `TenantDetails`, `ROLE_LABEL`, `homePath`
- Produces: dados de layout `{ tenant: TenantDetails }`; `tenantNav(tenant): NavSection[]`

- [ ] **Step 1: Testes que falham**
  - `src/params.ts` (`export const params = defineParams({ slug: … })`, o formato do SvelteKit 3): `slug` aceita `^[a-z0-9]+(-[a-z0-9]+)*$` com 3 a 50 caracteres; recusa `..`, `../me`, `ATELIE`, `a--b`.
  - `tenantNav`: `owner` e `admin` → Início e Configurações; `sales` e `viewer` → só Início.
  - `TenantSwitcher`: o botão mostra a empresa atual, com nome acessível "Trocar de empresa, atual: Ateliê Lume"; lista com a atual marcada por `aria-current`; "Criar empresa" no fim; nome de 80 letras é cortado; funciona só com teclado.
  - Início: "Olá, Ana", nome da empresa e função; sem números nem gráficos.
  - `/`: com empresa, "Ir para minha empresa" → `homePath`; sem empresa, "Criar minha empresa"; sem sessão, como hoje.
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** O layout chama `GET /v1/t/{slug}`. Sem JavaScript, o seletor vira um link para `/empresas`, como o Sair do `UserMenu`. Em `/`, o texto passa a dizer que já dá para criar a conta e a empresa. Texto do Início: `EmptyState` "Sua empresa está pronta", "Clientes, orçamentos e propostas vão aparecer aqui conforme ficarem prontos.", com o atalho para Configurações se houver permissão.
- [ ] **Step 4: Rodar e ver passar.**
- [ ] **Step 5: Commit** `feat(web): área da empresa e troca de empresa`

---

### Task 9: Web — configurações da empresa

**Files:**
- Create: `routes/(app)/t/[slug=slug]/configuracoes/{+page.svelte,+page.server.ts}` e o teste

**Interfaces:**
- Consumes: `tenantSchema` (Tarefa 7), dados de layout (Tarefa 8)

- [ ] **Step 1: Testes que falham**
  - Formulário com o nome atual e o endereço só para leitura, com a explicação "O endereço não muda, para os links antigos continuarem funcionando."
  - Sem `tenant.update`: `load` lança 403 e não devolve formulário; a `action` repassa o 403 da API.
  - Sucesso: "Nome da empresa atualizado", e o nome novo aparece no seletor sem recarregar.
- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.**
- [ ] **Step 4: Suíte completa do Vitest**, `svelte-check`, Prettier e ESLint, um de cada vez.
- [ ] **Step 5: Commit** `feat(web): configurações da empresa`

---

### Task 10: Ponta a ponta

**Files:**
- Create: `apps/web/tests/accounts/tenants.e2e.ts`, `apps/web/tests/e2e/tenants.e2e.ts`
- Modify: `tests/accounts/{helpers.ts,accounts.e2e.ts,a11y.e2e.ts}`, `playwright.config.ts` (`API_INTERNAL_URL` numa porta fechada: hoje a suíte sem API usa a 8080 e encontra a API de desenvolvimento, se ela estiver aberta)

**Interfaces:**
- Produces: `createTenant(page, name) -> Promise<string>` (o endereço). `signUp` passa a terminar em `/empresas/nova`; os cenários do bloco 1 que esperavam `/conta` vão até lá pelo endereço

- [ ] **Step 1: Cenários**

| Cenário | Verificação |
|---|---|
| Primeira empresa | Cadastro → `/empresas/nova` → criar → `/t/{slug}`; sair e entrar volta para ela |
| Duas abas, duas empresas | Configurações de A e de B abertas; renomear nas duas; cada nome na sua, também depois de recarregar |
| Criar numa aba com outra aberta | A outra aba continua conectada depois da troca do cookie |
| Empresa alheia | Outra pessoa abre `/t/{slug}` e vê "Página não encontrada", igual a um endereço inventado |
| Troca pelo teclado | Abrir o seletor, escolher B, chegar a `/t/b` |
| Sem JavaScript | Criar empresa, renomear e ir à lista |
| API fora do ar (em `tests/e2e/tenants.e2e.ts`, a suíte que roda sem a API) | Com um cookie de sessão qualquer, `/t/atelie-lume` mostra "Serviço indisponível no momento" e não vai para `/entrar` |
| Acessibilidade | axe em `/empresas`, `/empresas/nova`, Início, Configurações e com o seletor aberto: 2 temas, 1280 e 375 px, sem rolagem horizontal, com nome de 80 letras |

- [ ] **Step 2: Rodar** as duas suítes do Playwright, uma depois da outra, até passar.
- [ ] **Step 3: Quebrar de propósito, uma por vez, e ver um teste falhar:** a policy `tenants_active`, a limpeza da outra variável em `enter`, a checagem de permissão no extrator, a trava da criação e o filtro de `slug`.
- [ ] **Step 4: Commit** `test(web): empresas de ponta a ponta`

---

### Task 11: Medição, documentação e revisão

**Files:**
- Modify: `docs/security/{security-architecture,threat-model,security-checklist,security-test-results}.md`, `docs/specs/etapa-4-seguranca-e-autenticacao.md` (marcar os 4 critérios, com o arquivo de teste de cada um), `README.md`
- Create: `docs/architecture/modelo-de-dados.md` (diagrama ER em Mermaid, com as tabelas que existem), `docs/planning/etapa-4-bloco-2-decisoes-e-pendencias.md`

- [ ] **Step 1: Medir** e registrar em `security-test-results.md`:
  - consultas de `GET /v1/t/{slug}`, contadas com `RUST_LOG=sqlx::query=debug` (no máximo 2 até a permissão, fora a transação);
  - `EXPLAIN` da consulta de vínculo usando o índice por pessoa;
  - JavaScript inicial das páginas públicas (`report-bundle.ts`), abaixo de 100 KB.
- [ ] **Step 2: Revisão independente** do intervalo de commits do bloco, com um revisor sem contexto e o "Foco da revisão" deste plano. Corrigir o que for importante, cada item com teste que falha antes; o resto vai para as pendências.
- [ ] **Step 3: Suítes completas** da API e do site, uma por vez, e `api.ps1 check`.
- [ ] **Step 4: Commit** `docs: resultados do bloco 2 da Etapa 4`

## Fora deste bloco

Convites (e o atalho para convidar, no Início), lista de membros, mudança de função, remoção, saída da empresa e conta de demonstração (bloco 3). Excluir empresa e consultar a auditoria (Etapa 6).
