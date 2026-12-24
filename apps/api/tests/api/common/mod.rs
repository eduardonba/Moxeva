//! Base dos testes de integração: um único banco (`app_test`) para todos eles.
//!
//! Criar um banco por teste custa de segundos a minutos num HD mecânico. Aqui o banco é criado
//! uma vez e mantido entre execuções; cada teste usa dados próprios (`unique_email`) e nunca
//! conta linhas que não são suas. Requer `DATABASE_URL` com uma role que tenha CREATEDB
//! (em dev: app_owner, ver database/init/02-dev-only.sql).
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

pub mod app;

use std::path::Path;

use serde_json::Value;
use sqlx::{
    Executor, PgPool, Postgres, Transaction,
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
        ],
    ),
    (
        "admin",
        &["tenant.update", "members.read", "members.manage"],
    ),
    ("sales", &[]),
    ("viewer", &[]),
];

pub struct TestDb {
    /// Role de runtime da API: é ela que prova que o RLS e os privilégios funcionam.
    pub app: PgPool,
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
            owner,
        }
    }

    /// Pessoa nova, para os testes que não passam pelo login.
    pub async fn user(&self) -> Uuid {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO users (id, email, name, password_hash) VALUES ($1, $2, 'Ana', 'x')",
        )
        .bind(id)
        .bind(unique_email("pessoa"))
        .execute(&self.app)
        .await
        .unwrap();
        id
    }

    /// Empresa nova, com a pessoa como Dono.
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
        self.join(&tenant, owner, "owner").await;
        tenant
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

    /// Transação da API (`app_user`) com estes contextos de RLS.
    pub async fn context(
        &self,
        tenant: Option<Uuid>,
        user: Option<Uuid>,
    ) -> Transaction<'static, Postgres> {
        begin(&self.app, tenant, user).await
    }

    /// Transação da dona das tabelas dentro da empresa, para o que a API não pode fazer.
    pub async fn as_owner(&self, tenant: &TestTenant) -> Transaction<'static, Postgres> {
        begin(&self.owner, Some(tenant.id), None).await
    }
}

pub struct TestTenant {
    pub id: Uuid,
    pub slug: String,
}

/// Conexões como as da API: sempre na role `app_user`.
pub fn app_pool(max_connections: u32) -> PgPool {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .after_connect(|conn, _| {
            Box::pin(async move { conn.execute("SET ROLE app_user").await.map(drop) })
        })
        .connect_lazy_with(options())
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
) -> Transaction<'static, Postgres> {
    let text = |id: Option<Uuid>| id.map(|id| id.to_string()).unwrap_or_default();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(
        "SELECT set_config('app.tenant_id', $1, true), set_config('app.user_id', $2, true)",
    )
    .bind(text(tenant))
    .bind(text(user))
    .execute(&mut *tx)
    .await
    .unwrap();
    tx
}

async fn prepare_database() {
    let base = base_url();
    let (server, _) = base.rsplit_once('/').expect("DATABASE_URL sem banco");
    let url = format!("{server}/{TEST_DATABASE}");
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
    Migrator::new(Path::new(MIGRATIONS))
        .await
        .unwrap()
        .run(&setup)
        .await
        .unwrap();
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
