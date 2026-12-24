# Etapa 4, bloco 3 — Membros e convites: plano de implementação

**Objetivo:** convidar pessoas por e-mail, mudar a função delas, removê-las e deixar cada uma sair, sem que ninguém ganhe mais poder do que lhe deram nem que uma empresa fique sem Dono.

**Arquitetura:** o convite é uma linha da empresa que só o dono do link consegue ler de fora dela, por um terceiro contexto de RLS (ADR-0018). Toda mudança de membro ou convite prende a linha da empresa e relê, já com a trava, o que quem pede pode fazer. A API diz à tela quais funções podem ser dadas e quem pode ser alterado; a tela não repete a regra.

**Stack:** a dos blocos 1 e 2. Nenhuma biblioteca nova.

**Especificação:** [etapa-4-seguranca-e-autenticacao.md](../specs/etapa-4-seguranca-e-autenticacao.md), seções 4.6, 4.7, 5, 6, 7, 8, 9 e 10 (**bloco 3**). ADRs: 0008 e 0018.

## Restrições globais

- Valem as restrições do [plano do bloco 1](etapa-4-bloco-1-plano.md#restrições-globais) e do [bloco 2](etapa-4-bloco-2-plano.md#restrições-globais): SQL só por macros em `src/`, sem `unwrap` fora de testes, textos em português, só tokens de estilo do projeto, nunca `tenant_id` nem `user_id` em corpo, resposta ou endereço.
- **O link do convite só existe no e-mail.** Nenhuma resposta, log ou registro de auditoria contém o link, o token ou o hash dele.
- Convite vale **7 dias**. Limites: **20 por hora** por empresa, **3 por hora** por empresa e e-mail, **50** em aberto por empresa.
- Páginas públicas abaixo de 100 KB de JavaScript inicial (gzip); toda tela funciona sem JavaScript.
- **Uma suíte pesada por vez**: compilação, Vitest e Playwright não rodam juntos nesta máquina. Cada tarefa roda o próprio módulo; as suítes completas rodam nas Tarefas 5, 9 e 11.
- A API e o site abertos nos terminais precisam ser parados antes da Tarefa 1 e voltam ao ar no fim.
- Depois de mudar consulta ou migration: `api.ps1 migrate` e `api.ps1 prepare`.
- Commits: um por tarefa, na `main`, sem push.

## Diferenças em relação à especificação

- **Trava com `FOR NO KEY UPDATE`, e não `FOR UPDATE`.** Testado no banco: `FOR UPDATE` faz quem só está abrindo a empresa esperar a mudança terminar; a outra não, e as duas impedem duas mudanças ao mesmo tempo.
- **Reenviar cria um convite novo e cancela o anterior.** O banco guarda só o hash do link, então não há como mandar o mesmo de novo. É o mesmo caminho de convidar outra vez, os 7 dias recomeçam, e quem reenviou passa a ser quem convida.
- **A lista de convites não tem páginas:** são no máximo 50 em aberto. Os vencidos continuam nela, marcados, até alguém reenviar ou cancelar, e contam no limite.
- **Mudar para uma função menor, remover ou sair cancela os convites em aberto da pessoa.** A especificação não citava a saída.
- **Limite novo de 3 convites por hora para o mesmo e-mail na mesma empresa**, para o reenvio não encher a caixa de alguém.
- **O limite de 5 empresas por Dono vale só ao criar.** Promover ou convidar como Dono não o confere: dentro de uma empresa, o banco não deixa ver as outras de quem está sendo promovido.
- **Sair fica em "Suas empresas"**, uma ação por linha. Vendas e Leitura não abrem Membros nem Configurações, e a saída precisa estar no mesmo lugar para todos.
- **O assunto do e-mail é fixo.** Os nomes da empresa e de quem convida vão só no corpo, para o convite não servir de propaganda no assunto.
- **Resposta perdida (pendência 1 do bloco 2):** a tela de criar empresa passa a mostrar as que a pessoa já tem, e a de link inválido leva a elas.

## Foco da revisão

1. **Administrador removido no instante em que convida ou promove alguém:** a ação é recusada, porque a função é relida com a trava. Tarefas 3 e 4.
2. **A conexão cai depois de aceitar o convite:** a pessoa abre o link de novo, lê que ele não funciona mais e encontra a empresa a um clique. Tarefa 8.
3. **Clique duplo ou duas abas aceitando o mesmo convite:** um vínculo só, e a segunda resposta é "link não funciona mais", nunca um erro interno. Tarefa 5.
4. **Remover a única pessoa da última página:** a lista mostra a página anterior, não uma vazia. Tarefas 2 e 9.
5. **E-mail convidado com maiúsculas ou espaços:** substitui o convite em aberto do mesmo endereço, e a conta com esse e-mail consegue aceitar. Tarefas 4 e 5.

## Contrato de erros

Acrescenta aos dos blocos 1 e 2:

| Status | `type` | Quando |
|---|---|---|
| 403 | `forbidden` | Mudar a própria função, dar uma função maior que a sua ou mexer em quem tem uma |
| 404 | `not-found` | Membro ou convite inexistente, já encerrado ou de outra empresa |
| 404 | `invalid-link` | Convite inventado, usado, vencido ou cancelado: sempre o mesmo corpo |
| 409 | `last-owner` | A mudança deixaria a empresa sem Dono |
| 409 | `invitation-limit` | Já há 50 convites em aberto |
| 409 | `invitation-other-email` | A sessão é de outro e-mail |
| 409 | `account-exists` | Criar conta pelo convite de um e-mail que já tem uma |
| 422 | `validation`, campo `email`, código `already_member` | Convidar quem já participa |

---

### Task 1: Tabela de convites e permissões do banco

**Files:**
- Create: `database/migrations/20261224000001_invitations.up.sql` e `.down.sql`
- Modify: `apps/api/tests/api/tenant_isolation.rs`, `apps/api/tests/api/common/mod.rs`

**Interfaces:**
- Produces:
  - Função SQL `app_current_token_hash() -> bytea` (nula sem contexto)
  - `TestDb::invite(&self, &TestTenant, by: Uuid, email: &str, role: &str) -> (Uuid, Token)`
  - `TestDb::token_context(&self, &Token) -> Transaction`

- [ ] **Step 1: Testes que falham** em `tenant_isolation.rs`. `CASES` ganha `tenant_invitations`, e com isso os cinco testes gerais de isolamento passam a cobri-la.

| Teste | Verificação |
|---|---|
| `link_mostra_so_o_proprio_convite` | Convites em A e B: no contexto do link de A aparece 1 convite, 0 empresas e 0 vínculos |
| `contexto_de_link_nao_escreve` | `UPDATE tenant_invitations` afeta 0 linhas; `INSERT` em convites e em vínculos falha com `42501` |
| `convite_nao_muda_de_dono_nem_some` | `UPDATE` de `email`, `role_key`, `token_hash`, `expires_at` e `invited_by`, e `DELETE`, falham com `42501` |
| `um_convite_em_aberto_por_email` | Segundo convite para `X@teste.example` com `x@teste.example` em aberto falha com `23505`; depois de cancelar o primeiro, passa |
| `convite_aceito_nao_pode_ser_cancelado` | Preencher `accepted_at` e `revoked_at` juntos falha com `23514` |
| `vinculo_so_muda_de_funcao` (substitui `vinculo_nao_muda_nem_some`) | `UPDATE` de `role_key` e `DELETE` funcionam na própria empresa e afetam 0 linhas de outra; `UPDATE` de `user_id` e de `tenant_id` falha com `42501` |

- [ ] **Step 2: Rodar e ver falhar.** `.\scripts\api.ps1 test --test api tenant_isolation::` → `relation "tenant_invitations" does not exist`.
- [ ] **Step 3: Escrever a migration.** As regras abaixo foram ensaiadas em `app_test`, numa transação desfeita, e se comportaram como a tabela acima.

```sql
CREATE TABLE tenant_invitations (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  email citext NOT NULL CHECK (char_length(email::text) BETWEEN 3 AND 254),
  role_key text NOT NULL REFERENCES roles,
  token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
  invited_by uuid NOT NULL REFERENCES users ON DELETE CASCADE,
  expires_at timestamptz NOT NULL,
  accepted_at timestamptz,
  revoked_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK (accepted_at IS NULL OR revoked_at IS NULL)
);
CREATE UNIQUE INDEX tenant_invitations_open_idx ON tenant_invitations (tenant_id, email)
  WHERE accepted_at IS NULL AND revoked_at IS NULL;
CREATE INDEX tenant_invitations_inviter_idx ON tenant_invitations (invited_by);

CREATE FUNCTION app_current_token_hash() RETURNS bytea LANGUAGE sql STABLE PARALLEL SAFE
  AS $$ SELECT decode(NULLIF(current_setting('app.token_hash', true), ''), 'hex') $$;

ALTER TABLE tenant_invitations ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_invitations FORCE ROW LEVEL SECURITY;
CREATE POLICY invitations_active ON tenant_invitations TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY invitations_by_token ON tenant_invitations FOR SELECT TO app_user
  USING (token_hash = (SELECT app_current_token_hash()));

GRANT EXECUTE ON FUNCTION app_current_token_hash() TO app_user;
GRANT SELECT, INSERT, UPDATE (accepted_at, revoked_at) ON tenant_invitations TO app_user;
GRANT UPDATE (role_key), DELETE ON tenant_memberships TO app_user;
```

- [ ] **Step 4: Rodar e ver passar** `tenant_isolation::`, `identity_schema::` e `migrations::`.
- [ ] **Step 5: Provar que dá para desfazer.** Em `app_test`, numa transação terminada em `ROLLBACK`: `down` deste bloco, `down` do bloco 2, `up` do bloco 2, `up` deste. Nenhum erro. Fecha a pendência 5 do bloco 2.
- [ ] **Step 6:** `api.ps1 migrate` no banco de desenvolvimento. **Commit** `feat(db): convites e mudança de vínculos`

---

### Task 2: Listar membros

**Files:**
- Create: `apps/api/src/modules/members/{mod.rs,authority.rs,repo.rs,routes.rs,dto.rs}`, `apps/api/src/shared/pagination.rs`
- Modify: `modules/mod.rs`, `modules/tenants/{access.rs,role.rs}`, `openapi.rs`, `tests/api/access.rs`
- Test: `apps/api/tests/api/members.rs`

**Interfaces:**
- Consumes: `Authorized<A>`, `TenantTx`, `Role`, `Permission` (bloco 2)
- Produces:
  - Marcadores `MembersRead` e `MembersManage`; `Role` passa a implementar `Deserialize` pela chave
  - `pagination::PageQuery { page: Option<i64> }` e `Page<T> { items, page, page_size, total }`, com `PAGE_SIZE = 25`. `page` menor que 1 ou que não é número dá 422; além da última, devolve a última. É o formato das listas da Etapa 5
  - `authority::Authority { permissions: Vec<Permission>, assignable: Vec<Role> }` e `authority::of(&mut TenantTx) -> Result<Authority, AppError>`: lido do banco para a pessoa da transação; `NotFound` se ela não participa mais. `assignable` são as funções cujas permissões ela tem por inteiro, e fica vazio sem `members.manage`
  - `Member { id, name, email, role, is_self, manageable, joined_at }`: `id` é o do vínculo; `manageable` é verdadeiro se não é a própria pessoa e a função dela está em `assignable`
  - `GET /v1/t/{slug}/members?page=` (`Authorized<MembersRead>`) → `MembersPage`: os campos de `Page<Member>` mais `assignable_roles: Vec<Role>`

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `lista_so_os_membros_da_empresa` | Ana em A e B, Bia em B: a lista de A tem só a Ana, com `is_self` |
| `lista_em_ordem_alfabetica_do_portugues` | Zeca, Ótavio, ana → ana, Ótavio, Zeca |
| `funcoes_que_cada_um_pode_dar` | Dono: as 4. Administrador: `admin`, `sales`, `viewer`; para ele, o Dono da lista vem com `manageable: false` |
| `paginas_de_25` | 26 membros: a página 2 tem 1; a 99 devolve a 2; `0` e `abc` dão 422 |
| `resposta_nao_tem_identificador_interno` | O texto não contém o `id` da empresa nem o da pessoa |

`access.rs` já chama toda rota nova com cada função e exige que Vendas e Leitura recebam 403.

- [ ] **Step 2: Rodar e ver falhar.** `api.ps1 test --test api members::` → 404 na rota.
- [ ] **Step 3: Implementar.** Ordem por `name COLLATE "pt-BR-x-icu", id`. A consulta também filtra por `tenant_id`, além do RLS (duas barreiras, ADR-0008).
- [ ] **Step 4: Rodar e ver passar** `members::` e `access::`.
- [ ] **Step 5: Commit** `feat(api): lista de membros`

---

### Task 3: Mudar função, remover e sair

**Files:**
- Create: `apps/api/src/modules/members/service.rs`
- Modify: `modules/members/{authority.rs,repo.rs,routes.rs,dto.rs}`, `modules/tenants/access.rs`, `shared/error.rs`
- Test: `apps/api/tests/api/member_changes.rs`

**Interfaces:**
- Consumes: `authority::of`, `Member` (Tarefa 2); `TestDb::invite` (Tarefa 1)
- Produces:
  - `authority::lock(&mut TenantTx) -> Result<Authority, AppError>`: prende a linha da empresa com `FOR NO KEY UPDATE` e só então, **em outra consulta**, lê a autoridade. Na mesma consulta, o PostgreSQL usaria os dados de antes da espera. Sem `members.manage`, `Forbidden`
  - `authority::lock_tenant(&mut TenantTx)`: só a trava, para sair e aceitar convite
  - `Authorized::refuse(&self, &AppState, Permission) -> AppError`: audita a recusa como o extrator já faz e devolve `Forbidden`
  - `repo::revoke_invitations_of(&mut TenantTx, user_id: Uuid) -> Result<u64, AppError>`
  - `PATCH /v1/t/{slug}/members/{id} {role}` → 200 `Member`; `DELETE …/{id}` → 204 (`Authorized<MembersManage>`); `POST /v1/t/{slug}/leave` → 204 (`Authorized<Member>`)
  - `AppError::LastOwner` (409)

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `ninguem_muda_a_propria_funcao` | Dono e Administrador: `PATCH` e `DELETE` no próprio vínculo dão 403, e nada muda |
| `so_concede_o_que_tem` | Administrador promovendo Vendas a `owner`: 403; a `admin`: 200 |
| `administrador_nao_toca_no_dono` | `PATCH` e `DELETE` do Dono: 403 |
| `dono_muda_e_remove_outro_dono` | 200 e 204 |
| `ultimo_dono_nao_sai` | `leave` dá 409 `last-owner`; com outro Dono, 204 |
| `dois_donos_saindo_juntos` | Duas saídas simultâneas, 10 rodadas: sempre um 204 e um 409, e sobra 1 Dono |
| `dois_donos_removendo_um_ao_outro` | Simultâneas, 10 rodadas: sobra sempre 1 Dono; a segunda recebe 404 |
| `perde_o_poder_enquanto_espera` | Uma transação do teste prende a empresa e remove o Administrador; o `PATCH` que ele já tinha enviado termina em 404, e o alvo não muda |
| `mudanca_vale_no_proximo_pedido` | Removido: 404 em `GET /v1/t/{slug}`, e a empresa some de `/v1/me`. Rebaixado: `permissions` nova |
| `convites_de_quem_perde_poder_sao_cancelados` | Administrador rebaixado a Vendas, removido ou que sai: os convites dele ficam cancelados, os de outros não. Promovido a Dono: continuam |
| `cada_mudanca_e_auditada_uma_vez` | `member.role_changed {from, to}`, `member.removed` e `member.left {role, invitations_revoked}`, com a pessoa afetada em `entity`. Pedir a função que ela já tem dá 200 e não audita |
| `membro_de_outra_empresa_nao_existe` | `id` de um vínculo de B, no endereço de A: 404; e B continua igual |
| `promover_quem_ja_e_dono_de_cinco` | 200; depois, criar a própria empresa dá 409 `tenant-limit` |

- [ ] **Step 2: Rodar e ver falhar.** `api.ps1 test --test api member_changes::`
- [ ] **Step 3: Implementar.** Ordem em toda mudança: `lock` → achar o alvo → recusar a própria pessoa → recusar função atual ou nova fora de `assignable` → conferir o último Dono → mudar → cancelar convites se a função nova não tem todas as permissões da antiga → auditar → `commit`. A recusa é auditada depois de desfazer a transação.
- [ ] **Step 4: Rodar e ver passar** `member_changes::`, `members::`, `access::` e `tenants::`.
- [ ] **Step 5: Commit** `feat(api): mudar função, remover e sair da empresa`

---

### Task 4: Convidar, reenviar e cancelar

**Files:**
- Create: `apps/api/src/modules/invitations/{mod.rs,repo.rs,service.rs,routes.rs,dto.rs}`
- Modify: `shared/mail/templates.rs`, `shared/rate_limit.rs`, `shared/validation.rs`, `shared/error.rs`, `openapi.rs`
- Test: `apps/api/tests/api/invitations.rs`

**Interfaces:**
- Consumes: `authority::lock`, `Authority::assignable`, `Authorized::refuse` (Tarefa 3)
- Produces:
  - `Invitation { id, email, role, invited_by, expires_at, expired, manageable }`, com `invited_by` sendo o nome
  - `GET /v1/t/{slug}/invitations` (`MembersRead`) → `Vec<Invitation>`, do mais novo para o mais antigo; `POST {email, role}` (`MembersManage`) → 201 `Invitation`; `POST …/{id}/resend` e `DELETE …/{id}` → 204
  - `templates::invitation(origin, &Token, tenant: &str, inviter: &str, role: Role) -> MailContent`, `kind: "invitation"`, link `/convite?token=…`
  - Limites `INVITATION_TENANT` (20 por hora) e `INVITATION_EMAIL` (3 por hora, por empresa e e-mail)
  - `AppError::InvitationLimit` (409)
  - `validation::name` passa a recusar caracteres invisíveis

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `convite_chega_por_email_e_nao_na_resposta` | O e-mail tem empresa, quem convidou, função e link; nem o corpo, nem os cabeçalhos do `POST` e do `GET`, nem a auditoria contêm o token ou o hash |
| `funcao_do_convite_segue_as_regras` | Administrador convidando como `owner`: 403, sem e-mail. Dono: 201 |
| `convidar_de_novo_substitui` | `Bia@Exemplo.com ` depois de `bia@exemplo.com`: um só em aberto, o link antigo cancelado, `invitation.resent` na auditoria |
| `administrador_nao_mexe_em_convite_de_dono` | Convidar de novo, reenviar ou cancelar um convite `owner`: 403, e ele continua valendo |
| `quem_ja_participa_nao_e_convidado` | 422 no campo `email`, código `already_member`, sem e-mail |
| `email_com_ou_sem_conta_recebe_igual` | `fingerprint()` igual nos dois casos |
| `reenviar_troca_o_link_e_o_prazo` | O link anterior deixa de valer, `expires_at` volta a 7 dias, `invited_by` passa a ser quem reenviou |
| `cancelar_e_definitivo` | 204; de novo, 404; o convite some da lista |
| `cada_acao_e_auditada` | `invitation.created`, `invitation.resent` e `invitation.revoked`, uma vez cada, com `{role}` e sem o e-mail convidado |
| `cinquenta_em_aberto` | Com 49, dois convites simultâneos: um 201 e um 409; reenviar com 50 funciona |
| `limites_por_hora` | O 21º da empresa e o 4º para o mesmo e-mail dão 429; o de outra empresa para esse e-mail passa |
| `removido_enquanto_convida` | Uma transação do teste prende a empresa e remove o Administrador; o `POST` que ele já tinha enviado termina em 404, sem convite e sem e-mail |
| `nome_recusa_caracteres_invisiveis` (em `validation.rs`) | Texto invertido (`U+202E`), espaço de largura zero (`U+200B`), `U+2028`, `U+3164` e nome só de `U+200D` são recusados; `👩‍🚀 Ótica` e `José` passam |
| `convite_escapa_os_nomes` (em `templates.rs`) | Empresa `<b>A&B</b>`: escapada no HTML; o assunto é `Você recebeu um convite no Moxeva` |

- [ ] **Step 2: Rodar e ver falhar.** `api.ps1 test --test api invitations::`
- [ ] **Step 3: Implementar.** Convidar e reenviar usam a mesma função: cancela o convite em aberto do e-mail, se houver, e grava outro. O e-mail sai depois do `commit`, por `background.spawn`, como no cadastro. Invisíveis: `U+00AD`, `U+115F–1160`, `U+200B`, `U+200E–200F`, `U+2028–202E`, `U+2060–206F`, `U+3164`, `U+FEFF`, `U+FFA0` e `U+E0000–E007F`; `U+200C` e `U+200D` só junto de outros caracteres, porque emojis e algumas escritas precisam deles.
- [ ] **Step 4: Rodar e ver passar** `invitations::`, `access::`, `account::`, `tenant_create::` e os testes de unidade (`api.ps1 test --lib`).
- [ ] **Step 5: Commit** `feat(api): convidar pessoas por e-mail`

---

### Task 5: Abrir e aceitar o convite

**Files:**
- Modify: `modules/tenants/context.rs`, `modules/invitations/{repo.rs,service.rs,routes.rs,dto.rs}`, `shared/error.rs`, `modules/auth/service.rs` (`require_policy` visível no crate), `tests/api/tenant_context.rs`, `tests/logs.rs`
- Test: `apps/api/tests/api/invitation_accept.rs`

**Interfaces:**
- Consumes: `lock_tenant` (Tarefa 3); `session::{create, rotate, cookie}`, `insert_account` (bloco 1)
- Produces:
  - `TokenTx::begin(&PgPool, &Token) -> Result<Option<TokenTx>, AppError>`: vazio se o convite não existe, foi usado, venceu ou foi cancelado
  - `TokenTx::invitation(&self) -> &OpenInvitation { id, email, role }`; `TokenTx::conn(&mut self)`
  - `TokenTx::describe(self) -> Result<InvitationDetails, AppError>`: passa para a empresa, lê só o nome dela e o de quem convidou, e termina
  - `TokenTx::enter(self, user_id: Uuid) -> Result<TenantTx, AppError>`: em nome de quem aceita
  - `switch` define as **três** variáveis na mesma consulta, e só uma tem valor
  - `POST /v1/invitations/inspect {token}` (`public`) → `{ tenant, invited_by, role, email, has_account }`
  - `POST /v1/invitations/accept {token}` (`session`) → 200 `{slug}` e cookie novo
  - `POST /v1/invitations/signup {token, name, password}` (`public`) → 201 `{slug}` e cookie
  - `AppError::{InvitationOtherEmail, AccountExists}` (409)

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `abrir_um_contexto_limpa_os_outros` (em `tenant_context.rs`) | Depois de `enter` e de `describe`, só `app.tenant_id` tem valor; `TokenTx` não vê empresa nem vínculo |
| `abrir_nao_gasta_o_convite` | Dois `inspect` seguidos dão 200 com empresa, quem convida, função, e-mail e `has_account` certo com e sem conta |
| `link_que_nao_vale_responde_sempre_igual` | Inventado, malformado, usado, vencido e cancelado: `fingerprint()` igual nas três rotas; nenhum vínculo nasce |
| `aceitar_com_o_email_convidado` | 200; participa com a função do convite; o cookie antigo dá 401 e o novo funciona |
| `aceitar_com_outro_email` | 409 `invitation-other-email`; o convite continua valendo |
| `email_com_maiusculas` | Convite para `Bia@Exemplo.com`, conta `bia@exemplo.com`: aceita |
| `criar_conta_pelo_convite` | 201; a pessoa entra com a senha escolhida e participa. Senha fraca: 422, e o convite não é gasto |
| `convite_de_quem_ja_tem_conta_nao_cria_outra` | `signup` dá 409 `account-exists`; nome e senha da conta não mudam |
| `aceitar_duas_vezes_ao_mesmo_tempo` | Simultâneos, 10 rodadas: um 200 e um 404; 1 vínculo e 1 `invitation.accepted` |
| `cancelado_enquanto_aceita` | Uma transação do teste prende a empresa e remove quem convidou; o aceite que esperava dá 404 e não cria vínculo nem conta |
| `corpo_nao_escolhe_a_funcao` | `role`, `tenant` ou `email` no corpo: 422 |
| `limite_por_ip` | Os três juntos somam no `TOKEN_IP`: o 31º em 15 minutos dá 429 |
| `logs_sem_segredos` (em `logs.rs`) | Convidar, abrir, aceitar e criar conta com `RUST_LOG=debug`: o log não tem token, hash, link, senha nem o e-mail convidado |

- [ ] **Step 2: Rodar e ver falhar.** `api.ps1 test --test api invitation_accept::`
- [ ] **Step 3: Implementar.** Aceitar: `TokenTx::begin` → conferir o e-mail → `enter` → `lock_tenant` → `UPDATE … SET accepted_at = now()` com todas as condições de validade, que devolve vazio se outro pedido chegou antes → vínculo → auditoria → `rotate` → `commit`. Criar conta segue o cadastro do bloco 1: o hash da senha é calculado fora da transação, e o e-mail sai do convite, nunca do corpo. `auth.signup` é auditado antes de entrar na empresa, como no cadastro comum, e `invitation.accepted` {role} já dentro dela.
- [ ] **Step 4: Rodar e ver passar** a suíte completa da API e `api.ps1 check`. Regenerar `docs/api/openapi.json` e os tipos do site (`api:types`).
- [ ] **Step 5: Commit** `feat(api): abrir e aceitar convites`

---

### Task 6: Conta de demonstração

**Files:**
- Modify: `apps/api/src/{main.rs,cli.rs}`, `scripts/api.ps1`, `README.md`
- Test: `apps/api/tests/api/seed_demo.rs`

**Interfaces:**
- Produces: `cli::seed_demo() -> CliResult` e o comando `api seed-demo`; `cli::seed(&Settings, &PgPool) -> Result<Secret, …>`, que o teste chama direto

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `cria_conta_e_empresa_de_demonstracao` | `demo@moxeva.example` entra com a senha devolvida e é Dono de "Empresa de demonstração" |
| `rodar_de_novo_nao_muda_nada` | Erro que diz para usar "Esqueci minha senha"; a senha anterior continua valendo |
| `so_roda_em_desenvolvimento` | O executável, chamado com `API_ENV=production`, termina com erro antes de qualquer conexão com o banco |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** com as mesmas funções do cadastro e da criação de empresa. A senha é aleatória (24 caracteres) e aparece uma vez no terminal, nunca nos logs.
- [ ] **Step 4: Rodar e ver passar** `seed_demo::`. **Commit** `feat(api): conta de demonstração para desenvolvimento`

---

### Task 7: Peças do site

**Files:**
- Create: `apps/web/src/lib/components/ui/native-select/{NativeSelect.svelte,index.ts}`, `lib/components/ui/confirm-form/{ConfirmForm.svelte,index.ts}`, `lib/schemas/invitation.ts`, `lib/features/members/expiry.ts`, `lib/utils/slug.ts`
- Modify: `lib/components/ui/pagination/Pagination.svelte`, `lib/features/account/SessionList.svelte`, `lib/features/tenants/{nav.ts,roles.ts}`, `lib/server/api/problem.ts`, `hooks.server.ts`, `params.ts`, `routes/sair/+page.server.ts`, `routes/dev/ui` (as duas peças novas)
- Test: um `*.spec.ts` ao lado de cada peça

**Interfaces:**
- Produces:
  - `NativeSelect`: `<select>` do navegador com a aparência dos campos; funciona dentro de `Field` e sem JavaScript
  - `ConfirmForm { action, fields: Record<string, string>, label, accessibleLabel?, title, description, confirmLabel, onresult? }`: botão que abre o diálogo e envia ao confirmar; sem JavaScript, envia direto. `SessionList` passa a usá-lo
  - `Pagination` ganha `href?: (page: number) => string`: com ele, as páginas são links
  - `ROLE_HINT: Record<Role, string>`: uma frase por função
  - `inviteSchema` (`email`, `role`)
  - `isSlug(value: string): boolean`, em `lib/utils/slug.ts`: a regra que hoje está em `params.ts`, que passa a usá-la
  - `describeExpiry(expiresAt: string, now: number): string` → `Vence em 5 dias`, `Vence hoje`, `Vencido`
  - `readProblem` traduz `last-owner`, `invitation-limit`, `invitation-other-email` e `account-exists`
  - `/sair` aceita o campo `voltar`, filtrado por `safeRedirect`

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `NativeSelect` | Rótulo, erro e valor ligados pelo `Field`; muda pelo teclado |
| `ConfirmForm` | O clique abre o diálogo sem enviar; Cancelar e Esc devolvem o foco ao botão; confirmar envia os campos uma vez, mesmo com clique duplo |
| `SessionList` | Os testes que já existem continuam passando, sem mudança |
| `Pagination` | Com `href`, a página atual tem `aria-current`, e Anterior na primeira não é link |
| `tenantNav` | `members.read` acrescenta Membros entre Início e Configurações |
| `describeExpiry` | 7 dias, 1 dia, hoje e vencido, no fuso `America/Sao_Paulo` |
| `readProblem` | Um texto próprio para cada `type` novo |
| `hooks.server` | Toda página de `(auth)` responde `Referrer-Policy: strict-origin`. Hoje é uma lista de duas, e `/entrar?voltar=/convite?token=…` também leva o token no endereço |
| `/sair` | `voltar=/convite?token=x` volta para lá; `voltar=//outro.site` vai para `/` |

- [ ] **Step 2: Rodar e ver falhar.** `npx --yes pnpm@12.30.1 --filter web test:unit --run <arquivos>`
- [ ] **Step 3: Implementar.**
- [ ] **Step 4: Rodar e ver passar** os mesmos arquivos, `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): peças para membros e convites`

---

### Task 8: Página do convite

**Files:**
- Create: `apps/web/src/routes/(auth)/convite/{+page.server.ts,+page.svelte}`
- Modify: `lib/features/auth/InvalidLink.svelte` (`description` opcional), `routes/(app)/empresas/nova/+page.svelte`, `scripts/report-bundle.ts`
- Test: `routes/(auth)/convite/{page.server.spec.ts,page.svelte.spec.ts}`, `routes/(app)/empresas/nova/page.svelte.spec.ts`

**Interfaces:**
- Consumes: rotas da Tarefa 5; `completeSignupSchema`, `applyProblem`, `relaySessionCookie` (bloco 1); `voltar` em `/sair` (Tarefa 7)
- Produces: actions `aceitar` e `criar-conta`

- [ ] **Step 1: Testes que falham**

| Situação | O que a tela mostra |
|---|---|
| Sem conta | "Entrar em {empresa}", quem convidou, a função, o e-mail só para leitura, nome e senha, botão "Criar conta e entrar" |
| Com conta, sem sessão | "Entrar para aceitar", que leva a `/entrar?voltar=/convite?token=…` |
| Sessão do e-mail convidado | Botão "Aceitar convite" |
| Sessão de outro e-mail | Os dois e-mails e o botão "Sair e usar o e-mail convidado", que volta para o convite |
| Link que não vale, com sessão | "Este link não funciona mais. Se você já aceitou o convite, a empresa está na sua lista." e "Ver suas empresas" |
| Link que não vale, sem sessão | O mesmo texto e "Entrar" |
| API fora do ar | Página de erro 503, nunca "link não funciona" |

E também: aceitar e criar conta copiam o cookie novo e vão para `/t/{slug}`; a senha nunca volta na resposta; o token não aparece nos dados enviados ao navegador além do próprio endereço; `/empresas/nova` lista as empresas de quem já tem alguma, com link para cada uma, e nada mostra a quem não tem.

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.**
- [ ] **Step 4: Rodar e ver passar**, com `check` e `lint`.
- [ ] **Step 5: Medir** com `build` e `bundle:report`: `/convite` abaixo de 100 KB.
- [ ] **Step 6: Commit** `feat(web): página do convite`

---

### Task 9: Membros, saída e atalho no Início

**Files:**
- Create: `apps/web/src/routes/(app)/t/[slug=slug]/membros/{+page.server.ts,+page.svelte}`, `lib/features/members/{MemberList.svelte,InvitationList.svelte,InviteForm.svelte}`, `routes/(app)/empresas/+page.server.ts`
- Modify: `routes/(app)/t/[slug=slug]/+page.svelte`, `routes/(app)/empresas/+page.svelte`, `scripts/report-bundle.ts`
- Test: um `*.spec.ts` por página e por componente

**Interfaces:**
- Consumes: tudo da Tarefa 7; rotas das Tarefas 2 a 4
- Produces: em `/membros`, `?pagina=` e as actions `convidar`, `reenviar`, `cancelar`, `funcao` e `remover`; em `/empresas`, a action `sair`, com o endereço conferido por `isSlug`

- [ ] **Step 1: Testes que falham**

| Peça | Verificação |
|---|---|
| `/membros` | Sem `members.read`, 403. Com ela e sem `members.manage`, só listas. Página além da última mostra a última. Cada action chama a rota certa e mostra o erro no lugar certo |
| `InviteForm` | Só as funções de `assignable_roles`, com a explicação da escolhida e Leitura como padrão. Depois de enviar, limpa o e-mail e avisa "Convite enviado para {e-mail}" |
| `MemberList` | Nome, e-mail, função e "Você" na própria linha. Só quem é `manageable` tem "Gerenciar", um `<details>` com a função e "Remover". O diálogo de remover diz que a pessoa perde o acesso agora e que os convites que ela enviou serão cancelados |
| `InvitationList` | E-mail, função, quem convidou e prazo; "Vencido" marcado. Reenviar avisa que o link anterior deixa de funcionar. Vazia: não aparece |
| `/empresas` | "Sair" em cada linha, com diálogo que diz que só um novo convite traz a pessoa de volta. Último Dono: "Você é o único Dono. Torne outra pessoa Dono antes de sair." |
| Início | Com `members.manage`, "Convidar pessoas" leva a Membros; sem ela, nenhum botão |
| Larguras | Nome e e-mail de 80 letras em 375 px, sem rolagem horizontal |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.**
- [ ] **Step 4: Rodar e ver passar** a suíte completa do Vitest, `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): membros, convites e saída da empresa`

---

### Task 10: Ponta a ponta

**Files:**
- Create: `apps/web/tests/accounts/members.e2e.ts`
- Modify: `tests/accounts/{helpers.ts,a11y.e2e.ts}`

**Interfaces:**
- Produces: `invite(page, address, email, role) -> Promise<string>` (o link, lido do e-mail)

- [ ] **Step 1: Cenários**

| Cenário | Verificação |
|---|---|
| Convidar quem não tem conta | Dono convida como Vendas; em outro navegador, o link cria a conta e abre a empresa, com menu só de Início |
| Convidar quem já tem conta | Link → entrar → volta ao convite → aceitar; outra aba da pessoa continua conectada |
| Outro e-mail conectado | Aviso → sair → de volta ao convite; nenhum vínculo criado |
| Link usado, cancelado e reenviado | Os antigos mostram a mesma mensagem; o reenviado funciona |
| Removido com a aba aberta | O próximo clique dá "Página não encontrada", e a empresa some da lista |
| Função mudada com a aba aberta | O próximo clique já mostra o menu da função nova |
| Último Dono | Não consegue sair; torna outra pessoa Dono e sai |
| Sem JavaScript | Convidar, mudar função, remover, cancelar, criar conta pelo convite e sair |
| Teclado | Abrir "Gerenciar", remover e confirmar, com o foco voltando a um lugar que existe |
| Acessibilidade | axe em todas as situações de `/convite`, em Membros (listas cheias, "Gerenciar" aberto, diálogo aberto, formulário com erro) e em "Suas empresas": 2 temas, 1280 e 375 px |

- [ ] **Step 2: Rodar** as duas suítes do Playwright, uma depois da outra, até passar.
- [ ] **Step 3: Quebrar de propósito, uma por vez, e ver um teste falhar:** a policy `invitations_by_token` sem `FOR SELECT`; a limpeza das outras variáveis em `switch`; a trava; a releitura da autoridade depois dela; a comparação de e-mail ao aceitar; as condições do `UPDATE` que gasta o convite; o cancelamento dos convites de quem sai; a conferência do último Dono; a regra de `assignable` ao reenviar; e `strict-origin` em `(auth)`.
- [ ] **Step 4: Commit** `test(web): membros e convites de ponta a ponta`

---

### Task 11: Medição, documentação e revisão

**Files:**
- Modify: `docs/security/{security-architecture,threat-model,security-checklist,security-test-results}.md`, `docs/specs/etapa-4-seguranca-e-autenticacao.md` (marcar os 4 critérios, com o arquivo de teste de cada um), `docs/architecture/modelo-de-dados.md`, `docs/decisions/0018-contextos-de-rls.md` (contexto de link implementado), `README.md`
- Create: `docs/planning/etapa-4-bloco-3-decisoes-e-pendencias.md`

- [ ] **Step 1: Medir** e registrar em `security-test-results.md`:
  - consultas até a permissão em `GET …/members` (no máximo 2, fora a transação);
  - `EXPLAIN` da abertura do convite usando o índice do hash;
  - JavaScript inicial das páginas públicas, abaixo de 100 KB.
- [ ] **Step 2: Revisão independente** do intervalo de commits do bloco, com um revisor sem contexto e o "Foco da revisão" deste plano. Corrigir o que for importante, cada item com teste que falha antes; o resto vai para as pendências.
- [ ] **Step 3: Suítes completas** da API e do site, uma por vez, e `api.ps1 check`.
- [ ] **Step 4: Commit** `docs: resultados do bloco 3 da Etapa 4`
- [ ] **Step 5:** subir a API e o site de novo para a pessoa testar.

## Fora deste bloco

Excluir empresa, consultar a auditoria, apagar e-mails de convites antigos e limites por plano (Etapa 6). Trocar o próprio e-mail. Convite por link que qualquer pessoa possa usar. Envio real de e-mail, que depende da escolha do provedor (D14).
