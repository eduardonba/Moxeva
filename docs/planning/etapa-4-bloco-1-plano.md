# Etapa 4, bloco 1 — Contas e sessões: plano de implementação

**Objetivo:** criar conta com e-mail confirmado, entrar, sair, recuperar e trocar a senha, e controlar os dispositivos conectados, com API, telas e testes.

**Arquitetura:** a API Rust guarda sessões e tokens no PostgreSQL só como hash e decide tudo o que é regra. O SvelteKit renderiza as telas, chama a API pelo servidor e repassa o cookie de sessão. E-mails e pedidos que revelariam a existência de uma conta rodam em segundo plano, para a resposta ser sempre igual.

**Stack:** Rust 1.100.1, Axum 0.8, SQLx 0.9 (macros verificadas), PostgreSQL 18, SvelteKit 3.5, Svelte 5, Superforms 3.1, Zod 4.6, Vitest 5, Playwright 1.66.

**Especificação:** [etapa-4-seguranca-e-autenticacao.md](../specs/etapa-4-seguranca-e-autenticacao.md). Este plano cobre só o **bloco 1** (seção 10). ADRs: 0009, 0017 e 0018.

## Restrições globais

- Comandos `cargo` por `scripts/api.ps1` (carrega o `.env`). Comandos web com `npx --yes pnpm@12.30.1 --filter web …`, na raiz do repositório.
- Vitest de navegador e Playwright rodam **sozinhos**, nunca junto com outra suíte ou com o lint. Playwright com `--workers=2`.
- Dependências novas com versão exata no web e só as desta lista:
  - API: `argon2 0.6`, `getrandom 0.4`, `sha2 0.11`, `hmac 0.13`, `validator 0.21` (`derive`), `time 0.3` (`serde`, `formatting`), `tokio-util 0.7` (`rt`), `lettre 0.11` (`default-features = false`; `builder`, `smtp-transport`, `pool`, `tokio1`, `tokio1-rustls`, `ring`, `rustls-native-certs`). Só em testes: `tokio` com `test-util`.
  - Web: `sveltekit-superforms 3.1.0`, `zod 4.6.7`.
- Em `src/`, SQL só com `query!`, `query_as!` ou `query_scalar!`; os testes podem usar as funções sem macro. Nada de `format!` em SQL. `inet` entra com `$1::text::inet` e sai com `host(ip)`, para não precisar de outra biblioteca.
- Senhas e tokens só trafegam em `Secret` ou `Token`, cujo `Debug` é redigido.
- `unwrap` e `expect` proibidos fora de testes. Clippy sem avisos.
- Textos da interface e dos e-mails em português, em sentence case. Identificadores em inglês. Só tokens de estilo do projeto, sem cor literal e sem `dark:`.
- Commits: um por tarefa, na `main`, sem push.

## Diferenças em relação à especificação

- **`tokio-util`** entra como dependência direta. Já está na árvore do projeto; usamos o `TaskTracker` para esperar as tarefas de fundo ao encerrar e nos testes.
- **`time`** também já está na árvore; vira direta para escrever datas em JSON.
- **`MAIL_DIR`** (padrão `.mail`) e **`SMTP_TLS`** (`starttls`, `implicit` ou `none`) são variáveis a mais. `none` é recusado em produção.
- **Um banco de testes compartilhado, em vez de um por teste** (seção 11 da especificação). Medido em 2026-12-22 no HD desta máquina: criar um banco leva de 16 s a 16 min, mesmo numa instância sem espera de disco. Os testes usam um único banco, `app_test`, criado uma vez, com `synchronous_commit = off` só nele (141 ms por gravação caem para 1 ms). Cada teste cria seus dados com e-mails únicos e nunca conta linhas que não são suas.
- **Lista de senhas comuns:** o arquivo de 100 mil do SecLists só tem 488 com 12 ou mais caracteres. Usamos o de 1 milhão, que tem 46.296, e embutimos as **10.000 primeiras** (cerca de 140 KB).
- **`changes`** existe em `audit_logs`, mas o código só passa a preenchê-la no bloco 3, onde há mudança para descrever.

## Foco da revisão

Situações que a especificação implica e que ganham teste na tarefa indicada:

1. **Dois envios ao mesmo tempo com o mesmo link** (clique duplo): só uma conta é criada e o outro recebe "link inválido". Tarefa 6.
2. **E-mail com maiúsculas ou espaços** (` Ana@Exemplo.com `): é a mesma conta no cadastro, no login e na recuperação. Tarefas 6 e 7.
3. **Senha com espaço no começo ou no fim, acento e emoji:** é guardada como digitada e funciona no login. Tarefas 2 e 7.
4. **Dois pedidos de recuperação seguidos:** só o último link funciona, e nenhum funciona depois da troca. Tarefa 8.
5. **Sessão que termina com um formulário aberto:** a pessoa vai para `/entrar` e volta à mesma página depois. Tarefa 12.

## Contrato de erros

Todas as respostas são `application/problem+json`. O web decide pelo `type`, nunca pelo texto.

| Status | `type` | Quando |
|---|---|---|
| 400 | `invalid-body` | JSON malformado |
| 401 | `invalid-credentials` | E-mail ou senha incorretos |
| 401 | `unauthenticated` | Sem sessão, ou sessão vencida ou encerrada |
| 403 | `origin-mismatch` | Escrita sem o `Origin` do app |
| 404 | `invalid-link` | Token inventado, usado ou vencido: sempre o mesmo corpo |
| 415 | `unsupported-media-type` | Corpo que não é JSON |
| 422 | `validation` | Com `errors: [{ field, code, message }]` |
| 429 | `rate-limited` | Com `Retry-After` |
| 503 | `busy` | Fila de verificação de senha cheia |

Códigos de campo: `required`, `invalid_email`, `too_short`, `too_long`, `invalid_characters`, `common_password`, `contains_brand`, `contains_email`, `wrong_password`.

---

### Task 1: Tabelas de identidade, auditoria e base dos testes

**Files:**
- Create: `database/migrations/20261222000001_identity.up.sql` e `.down.sql`
- Create: `apps/api/tests/common/mod.rs`, `apps/api/tests/identity_schema.rs`
- Modify: `apps/api/tests/migrations.rs` e a seção 11 da especificação (banco de testes compartilhado)
- Create: `.cargo/config.toml` (raiz): `[env] SQLX_OFFLINE = "true"`
- Modify: `apps/api/Cargo.toml`, `scripts/api.ps1` (comando `prepare`), `infra/docker/api.Dockerfile` (`ENV SQLX_OFFLINE=true` no estágio de build), `.github/workflows/ci.yml` (testes com `SQLX_OFFLINE: "false"`)

**Interfaces:**
- Produces:
  - `tests/common::TestDb::new().await -> TestDb { app: PgPool, owner: PgPool }`. `app` executa `SET ROLE app_user` em cada conexão; `owner` serve só para preparar dados e mudar datas.
  - `unique_email(prefix: &str) -> String`
- Na primeira chamada do processo, `TestDb::new` troca o banco de `DATABASE_URL` por `app_test`, cria-o se não existir, aplica `ALTER DATABASE app_test SET synchronous_commit = off` e as migrations, sob um advisory lock. Também cria, só nesse banco, a policy `audit_test_reader` (`FOR SELECT TO app_owner USING (true)`): com `FORCE`, nem o dono lê `audit_logs`, e os testes precisam conferir o que foi gravado. Cada teste abre os próprios pools, de até 3 conexões, porque um pool não atravessa runtimes do Tokio. Os 3 testes de `tests/migrations.rs` passam a usar essa base.

- [ ] **Step 1: Escrever os testes que falham** em `identity_schema.rs`

| Teste | Verificação |
|---|---|
| `app_user_e_a_role_dos_testes` | `SELECT current_user` em `app` é `app_user` |
| `email_e_unico_sem_diferenciar_maiusculas` | segundo `INSERT` com `ANA@x.com` falha com `23505` |
| `token_exige_email_ou_usuario_conforme_a_finalidade` | `signup` com `user_id` e `password_reset` com `email` falham com `23514` |
| `app_user_nao_altera_nem_apaga_auditoria` | `UPDATE` e `DELETE` falham com `42501` |
| `dono_da_tabela_tambem_nao_altera_auditoria` | como `owner`, `UPDATE`, `DELETE` e `TRUNCATE` falham, cada um numa transação desfeita |
| `auditoria_de_conta_e_gravada_mas_nao_lida` | `INSERT` com `tenant_id` nulo funciona; o `SELECT` do mesmo `id` como `app_user` não acha nada |
| `tabela_sem_rls_precisa_estar_na_lista` | toda tabela com privilégio para `app_user` tem RLS `ENABLE` e `FORCE`, ou está em `["users", "user_sessions", "auth_tokens"]` |

- [ ] **Step 2: Rodar e ver falhar.** `.\scripts\api.ps1 test` → falha com `relation "users" does not exist`.

- [ ] **Step 3: Escrever a migration**

```sql
CREATE TABLE users (
  id uuid PRIMARY KEY,
  email citext NOT NULL UNIQUE CHECK (char_length(email::text) BETWEEN 3 AND 254),
  name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
  password_hash text NOT NULL,
  password_changed_at timestamptz NOT NULL DEFAULT now(),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE TRIGGER users_updated_at BEFORE UPDATE ON users
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE user_sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users ON DELETE CASCADE,
  token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
  created_at timestamptz NOT NULL DEFAULT now(),
  last_seen_at timestamptz NOT NULL DEFAULT now(),
  idle_expires_at timestamptz NOT NULL,
  absolute_expires_at timestamptz NOT NULL,
  ip inet NOT NULL,
  user_agent text CHECK (char_length(user_agent) <= 300)
);
CREATE INDEX user_sessions_user_idx ON user_sessions (user_id);
CREATE INDEX user_sessions_expiry_idx ON user_sessions (idle_expires_at);

CREATE TABLE auth_tokens (
  id uuid PRIMARY KEY,
  purpose text NOT NULL CHECK (purpose IN ('signup', 'password_reset')),
  email citext,
  user_id uuid REFERENCES users ON DELETE CASCADE,
  token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
  expires_at timestamptz NOT NULL,
  used_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK ((purpose = 'signup' AND email IS NOT NULL AND user_id IS NULL)
      OR (purpose = 'password_reset' AND user_id IS NOT NULL AND email IS NULL))
);
CREATE INDEX auth_tokens_expiry_idx ON auth_tokens (expires_at);

-- Sem chaves estrangeiras: o registro sobrevive à exclusão da pessoa ou da empresa.
CREATE TABLE audit_logs (
  id uuid PRIMARY KEY,
  tenant_id uuid,
  actor_user_id uuid,
  action text NOT NULL CHECK (char_length(action) <= 60),
  entity_type text,
  entity_id uuid,
  changes jsonb,
  ip_hash bytea,
  user_agent text CHECK (char_length(user_agent) <= 300),
  request_id uuid,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_logs_tenant_idx ON audit_logs (tenant_id, created_at DESC);
CREATE INDEX audit_logs_actor_idx ON audit_logs (actor_user_id, created_at DESC);

ALTER TABLE audit_logs ENABLE ROW LEVEL SECURITY;
ALTER TABLE audit_logs FORCE ROW LEVEL SECURITY;
CREATE POLICY audit_insert ON audit_logs FOR INSERT TO app_user
  WITH CHECK (tenant_id IS NULL OR tenant_id = (SELECT app_current_tenant()));
CREATE POLICY audit_select ON audit_logs FOR SELECT TO app_user
  USING (tenant_id = (SELECT app_current_tenant()));

CREATE FUNCTION forbid_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  RAISE EXCEPTION '% aceita apenas inserção', TG_TABLE_NAME;
END;
$$;
CREATE TRIGGER audit_logs_append_only BEFORE UPDATE OR DELETE OR TRUNCATE ON audit_logs
  FOR EACH STATEMENT EXECUTE FUNCTION forbid_change();

GRANT SELECT, INSERT, UPDATE ON users TO app_user;
GRANT SELECT, INSERT, UPDATE, DELETE ON user_sessions, auth_tokens TO app_user;
GRANT SELECT, INSERT ON audit_logs TO app_user;
```

`api.ps1 prepare` gera o `.sqlx` sem instalar o `sqlx-cli`: aplica as migrations, atualiza a data de `src/lib.rs` e roda `cargo check` com `SQLX_OFFLINE=false`, `SQLX_OFFLINE_DIR` apontando para `apps/api/.sqlx` e a role `app_owner`.

- [ ] **Step 4: Rodar e ver passar.** Depois `.\scripts\api.ps1 migrate` no banco de desenvolvimento.
- [ ] **Step 5: Commit** `feat(api): tabelas de identidade e auditoria`

---

### Task 2: Segredos, tokens e senhas

**Files:**
- Create: `apps/api/src/shared/secret.rs`, `apps/api/src/shared/token.rs`
- Create: `apps/api/src/modules/auth/mod.rs`, `apps/api/src/modules/auth/password.rs`, `apps/api/src/modules/auth/common_passwords.txt`
- Create: `scripts/update-common-passwords.ps1` (baixa do commit `c205c36a445bff37f8e58a9ec829105cd4975c58` do SecLists, filtra 12 ou mais caracteres, minúsculas, sem repetição, 10.000 primeiras)
- Modify: `apps/api/src/shared/config.rs` (passa a usar `shared::secret::Secret`), `apps/api/src/shared/error.rs` (`AppError::Busy` e `AppError::Internal(&'static str)`), `apps/api/Cargo.toml`

**Interfaces:**
- Produces:
  - `Secret::new(impl Into<String>)`, `expose() -> &str`; implementa `Deserialize` e `ToSchema` (string, formato `password`)
  - `Token::generate() -> Result<Token, AppError>` (32 bytes, 64 caracteres hexadecimais), `Token::parse(&str) -> Option<Token>`, `hash() -> [u8; 32]`, `expose() -> &str`
  - `check_policy(password: &str, email: &str) -> Result<(), PasswordIssue>`, com `PasswordIssue::{TooShort, TooLong, Common, ContainsBrand, ContainsEmail}`
  - `Passwords::new(max_parallel: usize, wait: Duration) -> Result<Passwords, AppError>`
  - `Passwords::hash(&self, Secret) -> Result<String, AppError>`
  - `Passwords::verify(&self, Secret, Option<String>) -> Result<Verdict, AppError>`, com `Verdict::{Match { needs_rehash: bool }, Mismatch}`

- [ ] **Step 1: Testes que falham** (unitários, no próprio arquivo)

| Teste | Verificação |
|---|---|
| `segredo_e_token_nao_aparecem_no_debug` | `format!("{x:?}")` não contém o valor |
| `tokens_sao_unicos_e_o_hash_e_sha256` | 1.000 tokens distintos; hash confere com vetor conhecido de `"0" * 64` |
| `parse_recusa_formato_invalido` | vazio, 63 caracteres, maiúsculas e `../` dão `None` |
| `politica_conta_caracteres_e_nao_bytes` | `"ção".repeat(4)` (12) passa; 11 emojis dão `TooShort`; 129 letras dão `TooLong` |
| `politica_recusa_senha_comum_marca_e_email` | `"Unbelievable"`, se estiver na lista, ou a primeira linha dela em maiúsculas → `Common`; `"minha-Moxeva-1"` → `ContainsBrand`; `"joana.silva!2026"` com `joana.silva@x.com` → `ContainsEmail`; `"ana-gosta-de-uva"` com `ana@x.com` passa (menos de 4 caracteres) |
| `lista_tem_pelo_menos_3000_senhas` | tamanho ≥ 3.000 e todas com 12 ou mais caracteres |
| `hash_usa_argon2id_com_os_parametros_da_spec` | começa com `$argon2id$v=19$m=19456,t=2,p=1$` |
| `senha_com_espacos_e_emoji_e_preservada` | hash de `"  senha 🔑 çá  "` confere com ela e não com a versão sem espaços |
| `hash_antigo_pede_atualizacao` | PHC com `t=1` → `Match { needs_rehash: true }` |
| `usuario_inexistente_nunca_confere` | `verify(s, None)` → `Mismatch` |
| `sem_vaga_responde_ocupado_com_ou_sem_usuario` | `Passwords::new(0, 10 ms)`: os dois casos dão `AppError::Busy`, o que prova que o e-mail inexistente também passa pelo hash |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** O hash roda em `spawn_blocking`, com a vaga do semáforo movida para dentro da tarefa, para continuar ocupada se a requisição for cancelada. O hash fictício é criado em `new` com os mesmos parâmetros. Em `Cargo.toml`, `[profile.dev.package.argon2]` e `[profile.dev.package.blake2]` com `opt-level = 3`: sem isso, cada hash leva segundos em modo de desenvolvimento.
- [ ] **Step 4: Rodar e ver passar.**
- [ ] **Step 5: Commit** `feat(api): senhas com Argon2id e tokens aleatórios`

---

### Task 3: Erros, validação, origem e identificação do cliente

**Files:**
- Create: `apps/api/src/shared/validation.rs`, `apps/api/src/shared/request.rs`, `apps/api/src/shared/origin.rs`
- Modify: `shared/error.rs`, `shared/config.rs`, `shared/middleware.rs`, `app.rs`, `cli.rs`, `tests/http.rs`, `.env.example`, `.gitignore`

**Interfaces:**
- Produces:
  - `AppError::{InvalidBody, UnsupportedMediaType, Validation(Vec<FieldError>), InvalidCredentials, Unauthenticated, InvalidLink, OriginMismatch, RateLimited { retry_after: Duration }}`, além dos existentes
  - `FieldError { field: &'static str, code: &'static str, message: String }`; `Problem.errors: Option<Vec<FieldError>>`, omitido quando vazio
  - `ValidatedJson<T>(pub T)`, extrator para `T: DeserializeOwned + Validate`
  - `RequestContext { ip: IpAddr, user_agent: Option<String>, request_id: Option<Uuid> }`, extrator; `rate_key(&self) -> String`
  - `AppState { db: PgPool, passwords: Passwords, settings: Arc<Settings> }`; `Settings { app_origin: String, audit_ip_key: Secret }`
- Consumes: `Passwords`, `Secret` (Tarefa 2)

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `json_malformado_da_400` · `tipo_errado_da_415` · `campo_desconhecido_da_422` | status e `type` da tabela de erros |
| `validacao_lista_os_campos` | `errors[0]` tem `field`, `code` e `message` em português |
| `escrita_sem_origin_e_recusada` | POST sem `Origin`, com outro e com `null` → 403; GET sem `Origin` → 200 |
| `ip_vem_do_bff_so_em_rede_privada` | par `127.0.0.1` ou `10.0.0.5` com `X-Forwarded-For: 203.0.113.9` usa o header; par `198.51.100.7` ignora |
| `forwarded_for_invalido_usa_o_endereco_da_conexao` | `"abc"` e `"1.1.1.1, 2.2.2.2"` são ignorados |
| `ipv6_conta_por_bloco_64` | `2001:db8::1` e `2001:db8::ffff` têm a mesma `rate_key`; `::ffff:203.0.113.9` vira IPv4 |
| `user_agent_e_cortado_em_300` | texto de 1.000 caracteres multibyte não quebra e tem 300 |
| `producao_recusa_configuracao_insegura` | sem `AUDIT_IP_KEY`, com `MAIL_TRANSPORT=file`, `SMTP_TLS=none` ou `PUBLIC_APP_ORIGIN=http://…` → `ConfigError` |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** `serve` passa a usar `into_make_service_with_connect_info::<SocketAddr>()`. A leitura do ambiente recebe uma função `Fn(&str) -> Option<String>`, para testar a configuração sem mexer em variáveis globais. `AUDIT_IP_KEY` em desenvolvimento, se ausente, é sorteada ao iniciar. A recusa por origem registra no log a origem recebida e a esperada, porque a porta do `vite dev` muda quando a 5173 está ocupada.
- [ ] **Step 4: Rodar e ver passar**, inclusive os 8 testes antigos.
- [ ] **Step 5: Commit** `feat(api): validação, origem e erros padronizados`

---

### Task 4: Limite de tentativas

**Files:**
- Create: `apps/api/src/shared/rate_limit.rs`
- Modify: `app.rs` (`AppState.limiter: Arc<RateLimiter>`), `cli.rs` (`sweep` a cada minuto)

**Interfaces:**
- Produces:
  - `Limit { name: &'static str, max: u32, window: Duration }` e as constantes `LOGIN_EMAIL_IP` (10, 15 min), `LOGIN_IP` (60, 15 min), `LOGIN_EMAIL` (100, 1 h), `MAIL_EMAIL` (3, 1 h), `MAIL_IP` (20, 1 h), `TOKEN_IP` (30, 15 min), `USER` (300, 1 min), `PUBLIC_IP` (120, 1 min)
  - `RateLimiter::new(max_entries: usize)`
  - `hit(&self, &'static Limit, subject: &str, scope: &str) -> Result<(), Duration>`: conta e, acima de `max`, devolve quanto falta
  - `hit_all(&self, &[(&'static Limit, &str, &str)]) -> Result<(), Duration>`: se um recusar, desfaz os já contados
  - `refund(…)`, `clear_subject(&'static Limit, subject)`, `sweep()`

- [ ] **Step 1: Testes que falham** (com `tokio::time::pause` e `advance`)

| Teste | Verificação |
|---|---|
| `recusa_depois_do_maximo_e_libera_no_fim_da_janela` | 10 passam, o 11º devolve `Duration` > 0; após 15 min, passa |
| `contadores_sao_independentes` | mesmo e-mail com outro IP não é afetado |
| `hit_all_desfaz_quando_um_limite_recusa` | o primeiro contador volta ao valor anterior |
| `limpar_a_conta_zera_todos_os_ips_dela` | `clear_subject(LOGIN_EMAIL_IP, email)` libera os dois IPs |
| `memoria_tem_teto` | com `max_entries = 2`, a terceira chave passa sem ser guardada e registra aviso; após `sweep` com janelas vencidas, volta a guardar |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** com janela fixa: `Mutex<HashMap<(nome, subject, scope), (início, contagem)>>`. Usar `tokio::time::Instant`.
- [ ] **Step 4: Rodar e ver passar.**
- [ ] **Step 5: Commit** `feat(api): limite de tentativas em memória`

---

### Task 5: E-mails e tarefas de fundo

**Files:**
- Create: `apps/api/src/shared/background.rs`, `apps/api/src/shared/mail/mod.rs`, `apps/api/src/shared/mail/templates.rs`
- Modify: `app.rs` (`AppState.mailer: Mailer` e `AppState.background: Background`), `cli.rs`, `shared/config.rs`, `.env.example` (remetente vira `Moxeva <nao-responda@localhost>`)

**Interfaces:**
- Produces:
  - `Mail { kind: &'static str, to: String, subject: String, html: String, text: String }`
  - `Mailer::{file(PathBuf), smtp(&SmtpSettings) -> Result, memory()}`; `send(&self, &Mail) -> Result<(), MailError>`; `sent(&self) -> Vec<Mail>` (só o de memória devolve algo)
  - `templates::{signup(origin, &Token), already_registered(origin), password_reset(origin, &Token), password_changed(origin)} -> MailContent`; `escape_html(&str) -> String`
  - `Background::new(max: usize)`; `spawn(&self, impl Future)`; `send_mail(&self, Mailer, Mail)`: 3 tentativas, com esperas de 2 s e 10 s; `idle(&self)`: espera as tarefas em curso

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `arquivo_e_gravado_com_nome_seguro` | destinatário `../../a@x.com` grava dentro da pasta, com `kind` e e-mail no nome |
| `links_apontam_para_o_app` | cadastro contém `{origin}/cadastro/confirmar?token=`; recuperação, `{origin}/recuperar-senha/nova?token=` |
| `email_de_cadastro_nao_leva_texto_de_quem_pediu` | `signup` não recebe nada além de origem e token (garantido pela assinatura); HTML e texto têm o mesmo link |
| `html_e_escapado` | `<script>"&'` sai como entidades |
| `falha_e_repetida_ate_3_vezes` | transporte que falha 2 vezes entrega na 3ª; com 3 falhas, registra erro **sem** o endereço nem o link |
| `smtp_entrega_a_mensagem` | um servidor SMTP mínimo no próprio teste (`TcpListener`) recebe remetente, destinatário, assunto com acento e as versões HTML e texto |
| `encerramento_espera_os_envios` | `idle()` só retorna depois da entrega |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** Acima de `max` tarefas, `spawn` descarta e registra aviso. `serve` chama `idle()` ao encerrar, com teto de 10 s. O HTML é uma tabela simples com estilo inline e o azul da marca; toda mensagem tem versão em texto.

Assuntos: "Confirme seu e-mail no Moxeva", "Você já tem uma conta no Moxeva", "Crie uma nova senha no Moxeva", "Sua senha do Moxeva foi alterada".

- [ ] **Step 4: Rodar e ver passar.**
- [ ] **Step 5: Commit** `feat(api): envio de e-mails em segundo plano`

---

### Task 6: Cadastro

**Files:**
- Create: `apps/api/src/modules/auth/{routes.rs,dto.rs,service.rs,repo.rs,session.rs}`, `apps/api/src/shared/audit.rs`
- Modify: `modules/mod.rs`, `openapi.rs`, `tests/common/mod.rs`
- Test: `apps/api/tests/signup.rs`

**Interfaces:**
- Consumes: tudo das Tarefas 1 a 5
- Produces:
  - `POST /v1/auth/signup`, `/v1/auth/signup/inspect`, `/v1/auth/signup/complete`
  - `Me { id: Uuid, name: String, email: String }`
  - `session::create(&mut PgConnection, user_id, &RequestContext) -> Result<Token, AppError>`; `session::cookie(&Token) -> HeaderValue`; `session::clear_cookie() -> HeaderValue`
  - `audit::record(&mut PgConnection, &Settings, &RequestContext, AuditEvent) -> Result<(), AppError>`; `AuditEvent { action: &'static str, actor: Option<Uuid>, entity: Option<(&'static str, Uuid)> }`
  - `tests/common::TestApp`: `post(path, json)`, `get(path)`, `with_cookie(&str)`, `from_ip(&str)`, `mails()`, `last_link(email) -> String` (token), `create_user(email, password)`
  - Toda rota declara `extensions(("x-access" = json!("public" | "session")))` no OpenAPI

- [ ] **Step 1: Testes que falham** em `signup.rs`

| Teste | Verificação |
|---|---|
| `resposta_e_identica_com_e_sem_conta` | mesmo status (202), corpo e nomes de headers |
| `email_novo_recebe_link_e_existente_recebe_aviso` | `kind` é `signup` e `already_registered` |
| `email_ignora_maiusculas_e_espacos` | conta `ana@x.com`; pedido ` ANA@X.com ` recebe `already_registered` |
| `inspecionar_nao_gasta_o_link` | duas vezes 200 com `{ email }`; depois `complete` funciona |
| `concluir_cria_conta_e_sessao` | 201, corpo `Me`, `Set-Cookie` exato: `__Host-sid=<64 hex>; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=2592000` |
| `banco_guarda_so_o_hash` | nem o token do link nem o da sessão aparecem em `auth_tokens` e `user_sessions` |
| `senha_recusada_nao_gasta_o_link` | senha comum → 422 `common_password`; mesma chamada com senha boa → 201 |
| `link_usado_vencido_ou_inventado_tem_a_mesma_resposta` | três corpos idênticos, 404 `invalid-link` |
| `dois_envios_ao_mesmo_tempo_criam_uma_conta` | `join!` de dois `complete`: um 201 e um 404; 1 linha em `users` com aquele e-mail |
| `novo_pedido_invalida_o_link_anterior` | o primeiro link dá 404 |
| `nome_com_link_ou_controle_e_recusado` | `"www.x.com"`, `"a://b"`, `"a\u{0}b"`, vazio e 81 caracteres → 422 em `name` |
| `limite_por_email_e_silencioso` | 4º pedido em 1 h: 202 e nenhum e-mail a mais |
| `limite_por_ip_responde_429` | 21º pedido do mesmo IP, com e-mails diferentes → 429 com `Retry-After` |
| `cadastro_e_auditado` | como `owner`: `auth.signup` com ator, `ip_hash` diferente do IP em texto e do SHA-256 dele |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** `signup` valida, aplica os limites e responde; a busca pela conta e o envio acontecem em `background.spawn`. `complete`: lê o token sem gastar, confere a política, calcula o hash **fora** da transação e só então abre a transação com `UPDATE auth_tokens SET used_at = now() WHERE … AND used_at IS NULL AND expires_at > now() RETURNING email`, cria a conta, a sessão e a auditoria. Violação de unicidade no e-mail vira `InvalidLink`.
- [ ] **Step 4: Rodar e ver passar.** Gerar `.sqlx` com `.\scripts\api.ps1 prepare`.
- [ ] **Step 5: Commit** `feat(api): cadastro com e-mail confirmado`

---

### Task 7: Entrar, sair e a sessão atual

**Files:**
- Create: `apps/api/src/modules/users/{mod.rs,routes.rs,dto.rs,repo.rs}`
- Modify: `modules/auth/{routes.rs,service.rs,repo.rs,session.rs}`
- Test: `apps/api/tests/login.rs`

**Interfaces:**
- Produces:
  - `POST /v1/auth/login`, `POST /v1/auth/logout`, `GET /v1/me`, `PATCH /v1/me`
  - `CurrentSession { session_id: Uuid, user: Me }`, extrator; sem sessão válida, `AppError::Unauthenticated`

- [ ] **Step 1: Testes que falham** em `login.rs`

| Teste | Verificação |
|---|---|
| `login_devolve_me_e_cookie_novo` | cada login gera token diferente; ` ANA@X.com ` entra |
| `senha_com_espacos_e_emoji_entra` | a mesma senha do cadastro funciona; sem os espaços, 401 |
| `senha_errada_e_email_inexistente_sao_iguais` | mesmo status (401), corpo e nomes de headers |
| `cookie_enviado_antes_do_login_nao_vira_sessao` | login com `__Host-sid` escolhido pelo cliente devolve outro valor, e o antigo segue 401 |
| `sessao_vence_por_inatividade_e_por_idade` | mudando as datas como `owner`: `idle_expires_at` ou `absolute_expires_at` no passado → 401 |
| `uso_renova_a_inatividade_no_maximo_a_cada_5_min` | com `last_seen_at` de 1 min, não muda; de 6 min, muda; a renovação nunca passa de `absolute_expires_at` |
| `sair_apaga_a_sessao_e_o_cookie` | 204, `Max-Age=0`; o token antigo dá 401; sair sem sessão também dá 204 |
| `decimo_primeiro_erro_da_429_e_outro_ip_entra` | 10 erros → 401; 11º, mesmo com a senha certa → 429; de outro IP, com a senha certa → 200 |
| `acertos_nao_gastam_o_limite` | 15 logins certos seguidos → todos 200 |
| `limite_por_conta_tem_teto_alto` | 100 erros vindos de 100 IPs → 401; o 101º → 429 |
| `login_atualiza_hash_antigo` | hash com `t=1` é regravado com `t=2` |
| `login_e_auditado_sem_o_email_digitado` | `auth.login`, `auth.login_failed` e `auth.logout`; na falha com e-mail inexistente, ator e entidade nulos |
| `limites_gerais` | 121ª chamada pública do mesmo IP em 1 min → 429; 301ª da mesma pessoa → 429 |
| `renomear_a_conta` | `PATCH /me` valida o nome; campo `email` no corpo → 422 |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** Ordem do login: validar, `hit_all` nos três limites, buscar a conta, `verify`. No acerto, `refund` nos três: contar antes de verificar impede que tentativas simultâneas passem do limite. `CurrentSession` lê sessão e pessoa numa consulta só, com `JOIN`, e aplica o limite `USER`. Rotas públicas aplicam `PUBLIC_IP`; cookie de sessão inválido também conta nele.
- [ ] **Step 4: Rodar e ver passar**; `prepare`.
- [ ] **Step 5: Commit** `feat(api): login, logout e sessão atual`

---

### Task 8: Recuperar e trocar a senha

**Files:**
- Modify: `modules/auth/{routes.rs,service.rs,repo.rs,dto.rs}`, `modules/users/routes.rs`
- Test: `apps/api/tests/password.rs`

**Interfaces:**
- Produces: `POST /v1/auth/password-reset`, `/v1/auth/password-reset/inspect`, `/v1/auth/password-reset/complete`, `PUT /v1/me/password`

- [ ] **Step 1: Testes que falham** em `password.rs`

| Teste | Verificação |
|---|---|
| `pedido_e_identico_com_e_sem_conta` | 202 igual; só a conta existente recebe e-mail |
| `so_o_ultimo_link_funciona` | o primeiro dá 404 e o segundo, 204 |
| `link_vale_30_minutos_e_uma_vez` | vencido e usado dão o mesmo 404 |
| `redefinir_encerra_todas_as_sessoes_e_avisa` | dois dispositivos → 401; `Set-Cookie` ausente; e-mail `password_changed` |
| `redefinir_invalida_links_pendentes` | nenhum outro link da conta funciona |
| `redefinir_libera_conta_bloqueada` | depois de 429, redefinir permite entrar do mesmo IP |
| `link_de_cadastro_nao_serve_para_redefinir` | 404 nos dois sentidos |
| `trocar_exige_a_senha_atual` | errada → 422 `wrong_password` em `current_password`; conta nos limites de login (11ª → 429) |
| `trocar_mantem_so_este_dispositivo_com_token_novo` | 204 com cookie novo; token antigo e outro dispositivo → 401 |
| `senha_nova_segue_a_politica` | marca, e-mail e senha comum → 422 em `new_password` |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** Hash sempre fora da transação. A redefinição apaga sessões, marca os outros tokens da conta como usados e chama `clear_subject` em `LOGIN_EMAIL_IP` e `LOGIN_EMAIL`.
- [ ] **Step 4: Rodar e ver passar**; `prepare`.
- [ ] **Step 5: Commit** `feat(api): recuperação e troca de senha`

---

### Task 9: Dispositivos, limpeza e contrato

**Files:**
- Modify: `modules/users/{routes.rs,repo.rs,dto.rs}`, `modules/auth/session.rs`, `cli.rs`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`
- Test: `apps/api/tests/sessions.rs`, `apps/api/tests/access.rs`, `apps/api/tests/logs.rs`

**Interfaces:**
- Produces:
  - `GET /v1/me/sessions -> Vec<SessionInfo>`, `DELETE /v1/me/sessions/{id}`, `DELETE /v1/me/sessions`
  - `SessionInfo { id, ip, user_agent, created_at, last_seen_at, current: bool }`
  - `session::cleanup(&PgPool) -> Result<u64, AppError>`, chamada de hora em hora por `serve`

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `lista_so_as_proprias_sessoes_validas` | duas pessoas: cada uma vê as suas; vencidas não aparecem; exatamente uma `current` |
| `encerrar_sessao_de_outra_pessoa_da_404` | e a sessão dela continua valendo (BOLA) |
| `encerrar_uma_e_encerrar_as_outras` | a encerrada dá 401; `DELETE /me/sessions` mantém a atual |
| `resposta_nao_expoe_hash_de_token` | o JSON não tem `token` |
| `limpeza_apaga_so_o_que_venceu` | sessões e tokens vencidos somem; os válidos ficam |
| `toda_rota_v1_declara_o_acesso` (`access.rs`) | percorre o OpenAPI: sem `x-access` falha; cada rota `session`, chamada sem cookie, dá 401 |
| `logs_nao_contem_segredos` (`logs.rs`) | captura os logs em nível `debug` durante cadastro, login errado e certo, recuperação e troca; nenhuma senha, token, cookie ou e-mail digitado aparece |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar** e regenerar `openapi.json` e `schema.d.ts`.
- [ ] **Step 4: Rodar tudo:** `.\scripts\api.ps1 check` e `.\scripts\api.ps1 test`.
- [ ] **Step 5: Commit** `feat(api): dispositivos conectados e inventário de acesso`

---

### Task 10: Base do web para sessão e formulários

**Files:**
- Create: `apps/web/src/lib/server/auth/{cookie.ts,session.ts}`, `apps/web/src/lib/server/api/problem.ts`, `apps/web/src/lib/utils/redirect.ts`, `apps/web/src/lib/schemas/{zod.ts,auth.ts}`, `apps/web/src/routes/+error.svelte`
- Modify: `src/lib/server/api/{client.ts,proxy.ts}`, `src/hooks.server.ts`, `src/app.d.ts`, `package.json`
- Test: um `.spec.ts` ao lado de cada módulo

**Interfaces:**
- Produces:
  - `apiFor(event: RequestEvent, fetchFn?: typeof fetch): ApiClient`, que envia cookie, `Origin`, `User-Agent`, `X-Forwarded-For` e `X-Request-Id`
  - `SESSION_COOKIE = '__Host-sid'`; `relaySessionCookie(cookies: Cookies, response: Response): void`
  - `SessionState = { kind: 'anonymous' } | { kind: 'active'; me: Me } | { kind: 'unavailable' }`; `loadSession(event): Promise<SessionState>`; `App.Locals.session`
  - `safeRedirect(raw: string | null, fallback = '/conta'): string`
  - `applyProblem(event, form, problem)`: 422 vira erro de campo; 429 e 503 viram mensagem do formulário; `unauthenticated` redireciona para `/entrar?voltar=…`
  - `schemas/zod.ts` exporta `z` com `z.config({ jitless: true })`; todo schema importa daqui

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `safeRedirect` | aceita `/conta?a=1#b`; volta ao padrão com `//evil.com`, `/\evil.com`, `https://evil.com`, `javascript:alert(1)`, `/%09/evil.com` decodificado, vazio e `null` |
| `relaySessionCookie` | copia só `__Host-sid`, com os atributos fixos do nosso lado; `Max-Age=0` apaga; ignora outros cookies |
| `apiFor` | envia os cinco headers e nenhum outro do cliente |
| proxy | passa a repassar `origin` e `user-agent` |
| `applyProblem` | um teste por linha: 422, 429 com minutos arredondados para cima, 503 e 401 |
| hook | sem cookie em `/(app)` → 303 para `/entrar?voltar=%2Fconta`, sem chamar a API; API fora → `unavailable`, sem redirecionar; páginas de `(app)` e `(auth)` com `private, no-store`; páginas com token com `no-referrer` |

- [ ] **Step 2: Rodar e ver falhar.** `… --filter web exec vitest --run --project server`
- [ ] **Step 3: Implementar.** O hook decide por `event.route.id`. Sessão indisponível vira erro 503 no `+layout.server.ts` de `(app)`, para usar o `+error.svelte` com a marca (erros lançados no hook usam a página estática do SvelteKit).
- [ ] **Step 4: Rodar e ver passar.**
- [ ] **Step 5: Commit** `feat(web): sessão, erros da API e redirecionamento seguro`

---

### Task 11: Telas públicas de conta

**Files:**
- Create: `src/lib/components/ui/password-input/`, `src/lib/features/auth/AuthCard.svelte`
- Create: `src/routes/(auth)/+layout.svelte` e as rotas `entrar`, `cadastro`, `cadastro/confirmar`, `recuperar-senha`, `recuperar-senha/nova` (cada uma com `+page.svelte` e `+page.server.ts`)
- Test: `password-input.svelte.spec.ts` e um `page.svelte.spec.ts` por tela

**Interfaces:**
- Consumes: `applyProblem`, `apiFor`, `relaySessionCookie`, `safeRedirect`, schemas (Tarefa 10); `Field`, `Input`, `Button`, `Alert` (Etapa 3)
- Produces: `PasswordInput` com as propriedades de `Input` e o botão "Mostrar senha" / "Ocultar senha" (`aria-pressed`)

| Tela | Título | Conteúdo |
|---|---|---|
| `/entrar` | Entrar | E-mail, senha, "Esqueci minha senha", "Criar conta" |
| `/cadastro` | Criar conta | E-mail; depois, "Confira seu e-mail", com o endereço e "Usar outro e-mail" |
| `/cadastro/confirmar` | Crie sua senha | E-mail confirmado (só leitura), nome, senha, dica "Use 12 caracteres ou mais. Uma frase funciona bem." |
| `/recuperar-senha` | Recuperar senha | E-mail; depois, "Se houver uma conta com este e-mail, o link chega em instantes." |
| `/recuperar-senha/nova` | Nova senha | Senha; depois vai para `/entrar` com "Senha alterada. Entre com a nova senha." |
| Link inválido (as duas com token) | Este link não funciona mais | "Ele pode ter vencido ou já ter sido usado." e botão para pedir outro |

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `PasswordInput` | alterna o tipo sem perder o valor nem o foco; funciona pelo teclado; nome acessível muda |
| `/entrar` | `autocomplete` `username` e `current-password`; erro geral em `role="alert"`; botão ocupado durante o envio |
| `/cadastro/confirmar` | `autocomplete="new-password"`; senha curta mostra erro ligado por `aria-describedby` e foca o campo; token inválido mostra a tela de link inválido |
| todas | um `h1`, título da aba certo |

- [ ] **Step 2: Rodar e ver falhar.** `… vitest --run --project client`, sozinho.
- [ ] **Step 3: Implementar** com form actions que funcionam sem JavaScript e Superforms com `zod4Client`. Quem já tem sessão e abre `/entrar` ou `/cadastro` vai para `/conta`.
- [ ] **Step 4: Rodar e ver passar.** Medir `bundle:report` com `/entrar` incluída: abaixo de 100 KB. Se passar, remover a validação de cliente do Superforms nessa tela (a API valida igual) e registrar.
- [ ] **Step 5: Commit** `feat(web): telas de cadastro, login e recuperação de senha`

---

### Task 12: Área da conta e página inicial

**Files:**
- Create: `src/routes/(app)/+layout.server.ts`, `src/routes/(app)/conta/+layout.svelte`, `conta/+page.*`, `conta/seguranca/+page.*`, `src/routes/sair/+page.server.ts`
- Create: `src/lib/features/account/{UserMenu.svelte,device.ts}`
- Modify: `src/routes/+page.svelte`, `src/routes/+page.server.ts`, `src/routes/page.svelte.spec.ts`

**Interfaces:**
- Produces: `describeDevice(userAgent: string | null): string` ("Chrome no Windows", "Safari no iPhone", "Navegador desconhecido"); `UserMenu` com Minha conta, Segurança e Sair

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `describeDevice` | Chrome, Edge, Firefox e Safari em Windows, macOS, Linux, Android e iPhone; nulo e lixo → "Navegador desconhecido" |
| `/conta` | mostra e-mail só para leitura e salva o nome com toast "Nome atualizado" |
| `/conta/seguranca` | senha atual errada aparece no campo certo; lista marca "Este dispositivo", que não tem botão de encerrar; "Encerrar os outros" pede confirmação e some se só houver um |
| sessão encerrada com o formulário aberto | a action responde 303 para `/entrar?voltar=%2Fconta%2Fseguranca` |
| `/sair` | GET não encerra nada (redireciona para `/`); POST encerra |
| `/` | sem sessão: "Entrar" e "Criar conta"; com sessão: "Ir para minha conta" |

- [ ] **Step 2: Rodar e ver falhar.**
- [ ] **Step 3: Implementar.** Sair é um formulário POST. A página inicial perde o aviso de fundação técnica e as amostras de cor, que já estão no catálogo; o estado da API continua discreto no rodapé.
- [ ] **Step 4: Rodar e ver passar.**
- [ ] **Step 5: Commit** `feat(web): conta, segurança e página inicial`

---

### Task 13: Ponta a ponta com API e banco reais

**Files:**
- Create: `apps/web/playwright.accounts.config.ts`, `apps/web/scripts/e2e-api.ts`, `apps/web/tests/accounts/{accounts.e2e.ts,a11y.e2e.ts,helpers.ts}`
- Modify: `apps/web/package.json` (`test:accounts`), `.github/workflows/ci.yml` (job "Contas de ponta a ponta"), `apps/web/tests/e2e/home.e2e.ts`

**Interfaces:**
- Produces: `e2e-api.ts` cria o banco `app_e2e` se não existir (só em `localhost` ou `127.0.0.1`, com `synchronous_commit = off`), aplica as migrations e inicia a API com `MAIL_DIR` temporário. O banco é mantido entre execuções, e cada cenário usa e-mails únicos; `readLink(email, kind): Promise<string>`

- [ ] **Step 1: Escrever os cenários**

| Cenário | Verificação |
|---|---|
| Ciclo completo | cadastro → link → senha → `/conta` → sair → entrar → recuperar → entrar com a senha nova; a antiga falha |
| Outro dispositivo | dois contextos de navegador; encerrar o outro o leva para `/entrar` na navegação seguinte |
| Voltar para onde estava | `/conta/seguranca` sem sessão → entrar → volta para lá |
| `voltar` malicioso | `/entrar?voltar=//evil.com` termina em `/conta` |
| Sem JavaScript | cadastro e login com `javaScriptEnabled: false` |
| Bloqueio | 11 senhas erradas mostram a mensagem de espera em minutos |
| Cookie | `httpOnly`, `secure`, `sameSite: 'Lax'`, sem `domain`; `document.cookie` não o mostra |
| CSP | nenhuma violação em nenhuma tela |
| Acessibilidade | axe sem violações em todas as telas novas, nos dois temas, a 1280 e 375 px, inclusive com erros visíveis |

- [ ] **Step 2: Rodar.** `… --filter web test:accounts`, sozinho. Cada falha é corrigida na tarefa de origem, com teste no nível mais baixo possível.
- [ ] **Step 3: Rodar também a suíte E2E antiga**, que continua sem precisar da API. Ela ganha um caso: com um cookie de sessão qualquer e a API fora do ar, `/conta` mostra a página de erro 503 com a marca, sem ir para o login.
- [ ] **Step 4: Commit** `test(web): contas de ponta a ponta`

---

### Task 14: Medição, documentação e verificação final

**Files:**
- Modify: `docs/security/{threat-model.md,security-checklist.md,security-test-results.md,security-architecture.md}`, `docs/setup/ambiente-de-desenvolvimento.md`, `README.md`, `docs/planning/etapa-3-decisoes-e-pendencias.md` (o título pequeno da página inicial sai da lista, se resolvido na Tarefa 12)

- [ ] **Step 1: Medir** o login na máquina de desenvolvimento em build de release (mediana e p95 de 50 logins) e registrar. Alvo da especificação: 100 a 500 ms. Fora dele, ajustar só `t` ou `m`, nunca abaixo de 19 MiB e `t=2`.
- [ ] **Step 2: Conferir os 7 critérios do bloco 1** da especificação, um por um, citando o teste que prova cada um.
- [ ] **Step 3: Atualizar** checklist, ameaças da seção 3.1 e o guia, com a pasta `.mail/` e as variáveis novas.
- [ ] **Step 4: Rodar tudo:** `check`, `test`, `svelte-check`, lint, Vitest, E2E e contas, em sequência, e `pnpm audit`. `cargo audit` e `cargo deny` rodam no CI.
- [ ] **Step 5: Commit** `docs: resultados do bloco 1 da Etapa 4`
- [ ] **Step 6: Revisão independente** de todo o bloco, com atenção a autenticação, sessões e vazamento de informação. Corrigir o que for crítico ou importante, com teste que falha antes.
