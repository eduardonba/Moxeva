//! Base dos testes de integração: um único banco (`app_test`) para todos eles.
//!
//! Criar um banco por teste custa de segundos a minutos num HD mecânico. Aqui o banco é criado
//! uma vez e mantido entre execuções; cada teste usa dados próprios (`unique_email`) e nunca
//! conta linhas que não são suas. Requer `DATABASE_URL` com uma role que tenha CREATEDB
//! (em dev: app_owner, ver database/init/02-dev-only.sql).
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

pub mod app;

use sqlx::{
    Executor, PgPool,
    migrate::MigrateDatabase,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tokio::sync::OnceCell;
use uuid::Uuid;

const TEST_DATABASE: &str = "app_test";

static READY: OnceCell<()> = OnceCell::const_new();

pub struct TestDb {
    /// Role de runtime da API: é ela que prova que o RLS e os privilégios funcionam.
    pub app: PgPool,
    /// Dona das tabelas: só para preparar dados e mudar datas.
    pub owner: PgPool,
}

impl TestDb {
    pub async fn new() -> Self {
        READY.get_or_init(prepare_database).await;
        let app = PgPoolOptions::new()
            .max_connections(3)
            .after_connect(|conn, _| {
                Box::pin(async move { conn.execute("SET ROLE app_user").await.map(drop) })
            })
            .connect_lazy_with(options());
        let owner = PgPoolOptions::new()
            .max_connections(2)
            .connect_lazy_with(options());
        Self { app, owner }
    }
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
    sqlx::migrate!("../../database/migrations")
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
