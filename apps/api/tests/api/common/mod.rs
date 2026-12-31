//! Base dos testes de integração: um único banco (`app_test`) para todos eles.
//!
//! Criar um banco por teste custa de segundos a minutos num HD mecânico. Aqui o banco é criado
//! uma vez e mantido entre execuções; cada teste usa dados próprios (`unique_email`) e nunca
//! conta linhas que não são suas. Requer `DATABASE_URL` com uma role que tenha CREATEDB
//! (em dev: app_owner, ver database/init/02-dev-only.sql).
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

pub mod app;

use std::{path::Path, time::Duration};

use api::shared::token::Token;
use serde_json::Value;
use sqlx::{
    AssertSqlSafe, Executor, PgConnection, PgPool, Postgres, Transaction,
    migrate::{MigrateDatabase, Migrator},
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tokio::sync::OnceCell;
use uuid::Uuid;

const TEST_DATABASE: &str = "app_test";
/// Lidas ao rodar, e não na compilação: mudar uma migration não recompila os testes.
const MIGRATIONS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../database/migrations");

static READY: OnceCell<()> = OnceCell::const_new();

/// Funções e permissões da seção 5 da especificação, por extenso para não copiar um erro do
/// código. O Dono vem primeiro e tem todas.
pub const MATRIX: [(&str, &[&str]); 4] = [
    (
        "owner",
        &[
            "tenant.update",
            "members.read",
            "members.manage",
            "owners.manage",
            "customers.write",
            "catalog.write",
            "budgets.write",
            "proposals.write",
            "audit.read",
            "billing.manage",
        ],
    ),
    (
        "admin",
        &[
            "tenant.update",
            "members.read",
            "members.manage",
            "customers.write",
            "catalog.write",
            "budgets.write",
            "proposals.write",
            "audit.read",
        ],
    ),
    (
        "sales",
        &["customers.write", "budgets.write", "proposals.write"],
    ),
    ("viewer", &[]),
];

pub struct TestDb {
    /// Role de runtime da API: é ela que prova que o RLS e os privilégios funcionam.
    pub app: PgPool,
    /// Role da administração do Moxeva, com só as colunas dela.
    pub admin: PgPool,
    /// Dona das tabelas: só para preparar dados e mudar datas.
    pub owner: PgPool,
}

impl TestDb {
    pub async fn new() -> Self {
        READY.get_or_init(prepare_database).await;
        let owner = PgPoolOptions::new()
            .max_connections(2)
            .connect_lazy_with(options());
        Self {
            app: app_pool(3),
            admin: admin_pool(2),
            owner,
        }
    }

    /// Suspende a empresa direto no banco, como a administração faria.
    pub async fn suspend(&self, tenant: Uuid, reason: &str) {
        sqlx::query(
            "INSERT INTO tenant_blocks (tenant_id, kind, reason) VALUES ($1, 'suspended', $2)",
        )
        .bind(tenant)
        .bind(reason)
        .execute(&self.admin)
        .await
        .unwrap();
    }

    pub async fn reactivate(&self, tenant: Uuid) {
        let done = sqlx::query("DELETE FROM tenant_blocks WHERE tenant_id = $1")
            .bind(tenant)
            .execute(&self.admin)
            .await
            .unwrap();
        assert_eq!(done.rows_affected(), 1);
    }

    /// Dá à pessoa o acesso à administração, sem passar pelo comando.
    pub async fn grant_admin(&self, user: Uuid) {
        sqlx::query("INSERT INTO platform_admins (user_id) VALUES ($1)")
            .bind(user)
            .execute(&self.owner)
            .await
            .unwrap();
    }

    /// Pessoa nova, para os testes que não passam pelo login.
    pub async fn user(&self) -> Uuid {
        self.person("Ana").await.0
    }

    /// Pessoa nova com este nome: o identificador e o e-mail.
    pub async fn person(&self, name: &str) -> (Uuid, String) {
        let (id, email) = (Uuid::now_v7(), unique_email("pessoa"));
        sqlx::query("INSERT INTO users (id, email, name, password_hash) VALUES ($1, $2, $3, 'x')")
            .bind(id)
            .bind(&email)
            .bind(name)
            .execute(&self.app)
            .await
            .unwrap();
        (id, email)
    }

    /// Empresa nova, com a pessoa como Dono. No maior plano: os testes que não são sobre limites
    /// não esbarram neles.
    pub async fn tenant(&self, owner: Uuid) -> TestTenant {
        self.tenant_named(owner, "Empresa de teste").await
    }

    pub async fn tenant_named(&self, owner: Uuid, name: &str) -> TestTenant {
        let id = Uuid::now_v7();
        let tenant = TestTenant {
            id,
            slug: format!("teste-{}", id.simple()),
        };
        let mut tx = self.context(Some(id), None).await;
        sqlx::query("INSERT INTO tenants (id, slug, name) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(&tenant.slug)
            .bind(name)
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        self.set_plan(&tenant, "team").await;
        self.join(&tenant, owner, "owner").await;
        tenant
    }

    /// Põe a empresa neste plano, sem troca marcada.
    pub async fn set_plan(&self, tenant: &TestTenant, plan: &str) {
        let mut tx = self.context(Some(tenant.id), None).await;
        let done = sqlx::query(
            "UPDATE subscriptions SET plan_key = $1, next_plan_key = NULL, next_plan_on = NULL",
        )
        .bind(plan)
        .execute(&mut *tx)
        .await
        .unwrap();
        assert_eq!(done.rows_affected(), 1);
        tx.commit().await.unwrap();
    }

    /// Coloca a pessoa na empresa com esta função.
    pub async fn join(&self, tenant: &TestTenant, user: Uuid, role: &str) {
        let mut tx = self.context(Some(tenant.id), None).await;
        sqlx::query(
            "INSERT INTO tenant_memberships (id, tenant_id, user_id, role_key)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(Uuid::now_v7())
        .bind(tenant.id)
        .bind(user)
        .bind(role)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }

    /// A tabela que `unaudited_pool` acha no lugar da auditoria. As outras conexões não a veem.
    pub async fn break_audit(&self) {
        self.owner
            .execute(
                "CREATE SCHEMA IF NOT EXISTS sem_auditoria;
                 CREATE TABLE IF NOT EXISTS sem_auditoria.audit_logs ();
                 GRANT USAGE ON SCHEMA sem_auditoria TO app_user, app_admin",
            )
            .await
            .unwrap();
    }

    /// Convite em aberto, sem passar pela API nem mandar e-mail: o identificador e o link.
    pub async fn invite(
        &self,
        tenant: &TestTenant,
        by: Uuid,
        email: &str,
        role: &str,
    ) -> (Uuid, Token) {
        let (id, token) = (Uuid::now_v7(), Token::generate().unwrap());
        let mut tx = self.context(Some(tenant.id), None).await;
        sqlx::query(
            "INSERT INTO tenant_invitations
               (id, tenant_id, email, role_key, token_hash, invited_by, expires_at)
             VALUES ($1, $2, $3::text::citext, $4, $5, $6, now() + interval '7 days')",
        )
        .bind(id)
        .bind(tenant.id)
        .bind(email)
        .bind(role)
        .bind(token.hash().as_slice())
        .bind(by)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
        (id, token)
    }

    /// Muda convites já enviados (em SQL), o que a API não deixa fazer.
    pub async fn change_invitations(&self, tenant: &TestTenant, change: &str) {
        let mut tx = self.as_owner(tenant).await;
        let sql = format!("UPDATE tenant_invitations SET {change}");
        tx.execute(AssertSqlSafe(sql)).await.unwrap();
        tx.commit().await.unwrap();
    }

    /// Todos os convites em aberto vencem, sem deixar de estar em aberto.
    pub async fn expire_invitations(&self, tenant: &TestTenant) {
        let old = "created_at = now() - interval '8 days', expires_at = now() - interval '1 day'
                   WHERE accepted_at IS NULL AND revoked_at IS NULL";
        self.change_invitations(tenant, old).await;
    }

    /// Vínculo da pessoa com a empresa e a função dela. Vazio se ela não participa.
    pub async fn membership(&self, tenant: &TestTenant, user: Uuid) -> Option<(Uuid, String)> {
        let mut tx = self.context(Some(tenant.id), None).await;
        sqlx::query_as("SELECT id, role_key FROM tenant_memberships WHERE user_id = $1")
            .bind(user)
            .fetch_optional(&mut *tx)
            .await
            .unwrap()
    }

    /// Quantas pessoas têm esta função na empresa.
    pub async fn count_role(&self, tenant: &TestTenant, role: &str) -> i64 {
        let mut tx = self.context(Some(tenant.id), None).await;
        sqlx::query_scalar("SELECT count(*) FROM tenant_memberships WHERE role_key = $1")
            .bind(role)
            .fetch_one(&mut *tx)
            .await
            .unwrap()
    }

    /// Convites da empresa que ninguém aceitou nem cancelou, do mais antigo para o mais novo.
    pub async fn open_invitations(&self, tenant: &TestTenant) -> Vec<Uuid> {
        let mut tx = self.context(Some(tenant.id), None).await;
        sqlx::query_scalar(
            "SELECT id FROM tenant_invitations
             WHERE accepted_at IS NULL AND revoked_at IS NULL ORDER BY id",
        )
        .fetch_all(&mut *tx)
        .await
        .unwrap()
    }

    /// Clientes de mentira, todos de uma vez, para testes de quantidade.
    pub async fn fill_customers(&self, tenant: &TestTenant, count: i32) {
        let mut tx = self.context(Some(tenant.id), None).await;
        sqlx::query(
            "INSERT INTO customers (id, tenant_id, kind, name, search_text)
             SELECT gen_random_uuid(), $1, 'person', 'Cliente ' || n, 'cliente ' || n
             FROM generate_series(1, $2) n",
        )
        .bind(tenant.id)
        .bind(count)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }

    /// Orçamentos de mentira, cada um com a versão 1 enviada neste instante (SQL).
    pub async fn fill_proposals(&self, tenant: &TestTenant, count: i32, sent_at: &str) {
        let mut tx = self.as_owner(tenant).await;
        fill_proposals(&mut tx, tenant.id, count, sent_at).await;
        tx.commit().await.unwrap();
    }

    /// Transação que prende a empresa: toda mudança de membro ou convite dela espera esta acabar.
    pub async fn lock_tenant(&self, tenant: &TestTenant) -> Transaction<'static, Postgres> {
        let sql = "SELECT 1 FROM tenants WHERE id = $1 FOR NO KEY UPDATE";
        self.lock_row(tenant, sql).await
    }

    /// Transação que prende a assinatura: quem confere um limite ou troca o plano espera.
    pub async fn lock_subscription(&self, tenant: &TestTenant) -> Transaction<'static, Postgres> {
        let sql = "SELECT 1 FROM subscriptions WHERE tenant_id = $1 FOR NO KEY UPDATE";
        self.lock_row(tenant, sql).await
    }

    async fn lock_row(
        &self,
        tenant: &TestTenant,
        sql: &'static str,
    ) -> Transaction<'static, Postgres> {
        let mut gate = self.as_owner(tenant).await;
        let locked = sqlx::query(sql)
            .bind(tenant.id)
            .execute(&mut *gate)
            .await
            .unwrap();
        assert_eq!(locked.rows_affected(), 1);
        gate
    }

    /// Espera `count` conexões pararem numa trava desta transação, ou na de quem já espera por ela.
    pub async fn wait_blocked(&self, gate: &mut PgConnection, count: i64) {
        let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
            .fetch_one(gate)
            .await
            .unwrap();
        let blocked = "WITH RECURSIVE blocked AS (
                         SELECT $1::int AS pid
                         UNION
                         SELECT a.pid FROM pg_stat_activity a
                         JOIN blocked b ON b.pid = ANY (pg_blocking_pids(a.pid)))
                       SELECT count(*) - 1 FROM blocked";
        let waiting = async {
            while sqlx::query_scalar::<_, i64>(blocked)
                .bind(pid)
                .fetch_one(&self.owner)
                .await
                .unwrap()
                < count
            {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(60), waiting)
            .await
            .expect("ninguém parou na trava");
    }

    /// Dois pedidos ao mesmo tempo na empresa: só seguem depois que os dois pararem na trava, para
    /// que corram de verdade. A trava é a que o primeiro deles encontra.
    pub async fn race<A, B>(
        &self,
        mut gate: Transaction<'static, Postgres>,
        first: impl Future<Output = A>,
        second: impl Future<Output = B>,
    ) -> (A, B) {
        let release = async {
            self.wait_blocked(&mut gate, 2).await;
            gate.commit().await.unwrap();
        };
        let (first, second, ()) = tokio::join!(first, second, release);
        (first, second)
    }

    /// O que foi auditado na empresa, em ordem: ação, quem fez e o que mudou.
    pub async fn events(&self, tenant: Uuid) -> Vec<(String, Option<Uuid>, Value)> {
        let events: Vec<(String, Option<Uuid>, Option<String>)> = sqlx::query_as(
            "SELECT action, actor_user_id, changes::text
             FROM audit_logs WHERE tenant_id = $1 ORDER BY id",
        )
        .bind(tenant)
        .fetch_all(&self.owner)
        .await
        .unwrap();
        events
            .into_iter()
            .map(|(action, actor, changes)| {
                let changes = changes.map_or(Value::Null, |text| text.parse().unwrap());
                (action, actor, changes)
            })
            .collect()
    }

    /// Sobre o quê foi cada evento da empresa, em ordem: tipo e identificador.
    pub async fn audited(&self, tenant: Uuid) -> Vec<(String, String)> {
        sqlx::query_as(
            "SELECT entity_type, entity_id::text
             FROM audit_logs WHERE tenant_id = $1 ORDER BY id",
        )
        .bind(tenant)
        .fetch_all(&self.owner)
        .await
        .unwrap()
    }

    /// Transação da API (`app_user`) com estes contextos de RLS.
    pub async fn context(
        &self,
        tenant: Option<Uuid>,
        user: Option<Uuid>,
    ) -> Transaction<'static, Postgres> {
        begin(&self.app, tenant, user, None).await
    }

    /// Transação da API em nome de quem tem o link de um convite.
    pub async fn token_context(&self, token: &Token) -> Transaction<'static, Postgres> {
        begin(&self.app, None, None, Some(token)).await
    }

    /// Transação da dona das tabelas dentro da empresa, para o que a API não pode fazer.
    pub async fn as_owner(&self, tenant: &TestTenant) -> Transaction<'static, Postgres> {
        begin(&self.owner, Some(tenant.id), None, None).await
    }
}

pub struct TestTenant {
    pub id: Uuid,
    pub slug: String,
}

/// Um banco só de um teste, parado numa versão antiga, para ensaiar uma migration. O `app_test`
/// não serve: já está migrado, e nele a dona lê a auditoria.
pub struct OldDatabase {
    url: String,
    pub owner: PgPool,
    pub app: PgPool,
}

impl OldDatabase {
    pub async fn at(version: i64) -> Self {
        let name = format!("app_migracao_{}", Uuid::now_v7().simple());
        let url = database_url(&name);
        Postgres::create_database(&url).await.unwrap();
        let options = options().database(&name);
        let owner = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(options.clone());
        migrator().await.run_to(version, &owner).await.unwrap();
        Self {
            url,
            owner,
            app: prepared_pool(options, 1, "SET ROLE app_user"),
        }
    }

    pub async fn drop(self) {
        self.app.close().await;
        self.owner.close().await;
        Postgres::drop_database(&self.url).await.unwrap();
    }
}

/// Precisa da dona das tabelas, no contexto da empresa: pela API toda proposta nasce rascunho. O
/// cliente delas está arquivado, para não entrar na conta dos ativos.
pub async fn fill_proposals(conn: &mut PgConnection, tenant: Uuid, count: i32, sent_at: &str) {
    let sql = format!(
        r#"WITH customer AS (
             INSERT INTO customers (id, tenant_id, kind, name, search_text, archived_at)
             VALUES (gen_random_uuid(), '{tenant}', 'person', 'Antigo', 'antigo', now())
             RETURNING id
           ), counter AS (
             INSERT INTO budget_counters AS c (tenant_id, last_number) VALUES ('{tenant}', {count})
             ON CONFLICT (tenant_id) DO UPDATE SET last_number = c.last_number + {count}
             RETURNING last_number - {count} AS first
           ), budget AS (
             INSERT INTO budgets (id, tenant_id, number, customer_id, title, search_text)
             SELECT gen_random_uuid(), '{tenant}', first + n, customer.id, 'Antigo', 'antigo'
             FROM counter, customer, generate_series(1, {count}) n
             RETURNING id
           )
           INSERT INTO proposals (id, tenant_id, budget_id, version, status, title, valid_until,
                                  document, total, link_id, link_hash, sent_at)
           SELECT gen_random_uuid(), '{tenant}', id, 1, 'sent', 'Antigo', app_today() + 10,
                  '{{"customer": {{"name": "Antigo"}}}}', 0, id, sha256(id::text::bytea), {sent_at}
           FROM budget"#
    );
    conn.execute(AssertSqlSafe(sql)).await.unwrap();
}

pub async fn migrator() -> Migrator {
    Migrator::new(Path::new(MIGRATIONS)).await.unwrap()
}

/// O texto desta migration com um trecho trocado. Ele precisa existir uma vez só: se a migration
/// mudar, o teste avisa.
pub fn altered(migration: &str, from: &str, to: &str) -> String {
    let sql = std::fs::read_to_string(Path::new(MIGRATIONS).join(migration)).unwrap();
    assert_eq!(sql.matches(from).count(), 1, "{from}");
    sql.replace(from, to)
}

/// Conexões como as da API: sempre na role `app_user`.
pub fn app_pool(max_connections: u32) -> PgPool {
    prepared_pool(options(), max_connections, "SET ROLE app_user")
}

/// Conexões como as da administração: sempre na role `app_admin`.
pub fn admin_pool(max_connections: u32) -> PgPool {
    prepared_pool(options(), max_connections, "SET ROLE app_admin")
}

/// Como as da API, mas toda escrita na auditoria falha: o banco acha antes uma tabela com o mesmo
/// nome, em que nada cabe. Quem usa cria a tabela com `break_audit`.
pub fn unaudited_pool() -> PgPool {
    prepared_pool(
        options(),
        3,
        "SET ROLE app_user; SET search_path = sem_auditoria, public",
    )
}

/// Conexões que rodam `prepare` ao abrir.
pub fn prepared_pool(
    options: PgConnectOptions,
    max_connections: u32,
    prepare: &'static str,
) -> PgPool {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .after_connect(move |conn, _| {
            Box::pin(async move { conn.execute(prepare).await.map(drop) })
        })
        .connect_lazy_with(options)
}

/// O que `GET /v1/me` mostra desta pessoa enquanto ela não participa de nenhuma empresa.
pub fn without_tenants(person: &Value) -> Value {
    let mut account = person.clone();
    account["tenants"] = Value::Array(Vec::new());
    account["last_tenant"] = Value::Null;
    account
}

/// E-mail que nenhum outro teste usa.
pub fn unique_email(prefix: &str) -> String {
    format!("{prefix}-{}@teste.example", Uuid::now_v7().simple())
}

/// Endereço IPv6 de documentação que nenhum outro teste usa.
pub fn unique_ip() -> String {
    let [.., a, b, c, d] = Uuid::now_v7().as_u64_pair().1.to_be_bytes();
    let [e, f, ..] = Uuid::now_v7().as_u64_pair().1.to_be_bytes();
    std::net::Ipv6Addr::from([0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, a, b, c, d, e, f])
        .to_string()
}

/// Código SQLSTATE de um erro do banco.
pub fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()?
        .code()
        .map(|code| code.into_owned())
}

fn base_url() -> String {
    std::env::var("DATABASE_URL").expect("DATABASE_URL ausente: rode por scripts/api.ps1 test")
}

/// Endereço de outro banco no mesmo servidor.
pub fn database_url(name: &str) -> String {
    let base = base_url();
    let (server, _) = base.rsplit_once('/').expect("DATABASE_URL sem banco");
    format!("{server}/{name}")
}

pub fn options() -> PgConnectOptions {
    base_url()
        .parse::<PgConnectOptions>()
        .expect("DATABASE_URL inválida")
        .database(TEST_DATABASE)
}

async fn begin(
    pool: &PgPool,
    tenant: Option<Uuid>,
    user: Option<Uuid>,
    token: Option<&Token>,
) -> Transaction<'static, Postgres> {
    let text = |id: Option<Uuid>| id.map(|id| id.to_string()).unwrap_or_default();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(
        "SELECT set_config('app.tenant_id', $1, true), set_config('app.user_id', $2, true),
                set_config('app.token_hash', coalesce(encode($3::bytea, 'hex'), ''), true)",
    )
    .bind(text(tenant))
    .bind(text(user))
    .bind(token.map(|token| token.hash().to_vec()))
    .execute(&mut *tx)
    .await
    .unwrap();
    tx
}

async fn prepare_database() {
    let url = database_url(TEST_DATABASE);
    if !sqlx::Postgres::database_exists(&url).await.unwrap() {
        sqlx::Postgres::create_database(&url).await.unwrap();
    }

    let setup = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options())
        .await
        .unwrap();
    // Só neste banco: perder os últimos testes numa queda de energia não importa.
    setup
        .execute("ALTER DATABASE app_test SET synchronous_commit = off")
        .await
        .unwrap();
    migrator().await.run(&setup).await.unwrap();
    // Com FORCE ROW LEVEL SECURITY nem a dona lê audit_logs. Esta policy existe só aqui,
    // para os testes conferirem o que foi gravado.
    setup
        .execute(
            "DROP POLICY IF EXISTS audit_test_reader ON audit_logs;
             CREATE POLICY audit_test_reader ON audit_logs FOR SELECT TO app_owner USING (true);",
        )
        .await
        .unwrap();
    setup.close().await;
}
