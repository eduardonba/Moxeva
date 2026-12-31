//! Planos e assinaturas: o que a migration faz com as empresas que já existem e as regras do banco.
use axum::http::StatusCode;
use serde_json::json;
use sqlx::{AssertSqlSafe, Executor};
use uuid::Uuid;

use crate::common::{
    OldDatabase, TestDb, altered, app::TestApp, fill_proposals, migrator, sqlstate,
};

const BEFORE: i64 = 20_261_230_000_001;
const MIGRATION: &str = "20261231000001_subscriptions.up.sql";

/// Pessoas, clientes, orçamentos e propostas de cada empresa: a primeira passa dos três limites do
/// Grátis.
const SIZES: [[i64; 4]; 2] = [[3, 60, 12, 12], [1, 0, 1, 1]];

/// Empresa, plano, troca marcada e provedor.
type Line = (Uuid, String, Option<String>, String);

/// O banco como era antes, com duas empresas.
struct OldCompanies {
    db: OldDatabase,
    tenants: [Uuid; 2],
}

impl OldCompanies {
    async fn new() -> Self {
        let db = OldDatabase::at(BEFORE).await;
        let tenants = [Uuid::now_v7(), Uuid::now_v7()];
        for (tenant, [people, customers, _, proposals]) in tenants.iter().zip(SIZES) {
            let mut tx = db.owner.begin().await.unwrap();
            let script = format!(
                "SELECT set_config('app.tenant_id', '{tenant}', true);
                 INSERT INTO tenants (id, slug, name)
                   VALUES ('{tenant}', 'teste-' || substr(md5('{tenant}'), 1, 20), 'Teste');
                 INSERT INTO users (id, email, name, password_hash)
                   SELECT gen_random_uuid(), '{tenant}-' || n || '@teste.example', 'Ana', 'x'
                   FROM generate_series(1, {people}) n;
                 INSERT INTO tenant_memberships (id, tenant_id, user_id, role_key)
                   SELECT gen_random_uuid(), '{tenant}', id, 'owner'
                   FROM users WHERE email::text LIKE '{tenant}-%';
                 INSERT INTO customers (id, tenant_id, kind, name, search_text)
                   SELECT gen_random_uuid(), '{tenant}', 'person', 'Cliente', 'cliente'
                   FROM generate_series(1, {customers});"
            );
            tx.execute(AssertSqlSafe(script)).await.unwrap();
            fill_proposals(&mut tx, *tenant, proposals as i32, "now()").await;
            tx.commit().await.unwrap();
        }
        Self { db, tenants }
    }

    /// O que cada empresa tem, contado de dentro dela.
    async fn sizes(&self) -> Vec<[i64; 4]> {
        let mut sizes = Vec::new();
        for tenant in self.tenants {
            let mut tx = self.db.app.begin().await.unwrap();
            set_tenant(&mut tx, tenant).await;
            let (people, customers, budgets, proposals) = sqlx::query_as(
                "SELECT (SELECT count(*) FROM tenant_memberships),
                        (SELECT count(*) FROM customers WHERE archived_at IS NULL),
                        (SELECT count(*) FROM budgets), (SELECT count(*) FROM proposals)",
            )
            .fetch_one(&mut *tx)
            .await
            .unwrap();
            sizes.push([people, customers, budgets, proposals]);
        }
        sizes
    }

    /// A assinatura de cada empresa, lida de dentro dela.
    async fn plans(&self) -> Vec<Vec<Line>> {
        let mut plans = Vec::new();
        for tenant in self.tenants {
            let mut tx = self.db.app.begin().await.unwrap();
            set_tenant(&mut tx, tenant).await;
            plans.push(
                sqlx::query_as(
                    "SELECT tenant_id, plan_key, next_plan_key, provider FROM subscriptions",
                )
                .fetch_all(&mut *tx)
                .await
                .unwrap(),
            );
        }
        plans
    }

    fn all_free(&self) -> Vec<Vec<Line>> {
        let free = |tenant| vec![(tenant, "free".to_owned(), None, "simulated".to_owned())];
        self.tenants.map(free).into()
    }

    /// Tabelas em que nem a dona escapa do isolamento.
    async fn forced(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT relname::text FROM pg_class
             WHERE relname IN ('tenants', 'subscriptions')
               AND relrowsecurity AND relforcerowsecurity ORDER BY 1",
        )
        .fetch_all(&self.db.owner)
        .await
        .unwrap()
    }

    /// Aplica a migration alterada e devolve o erro. Nada pode ter sobrado dela.
    async fn refuses(&self, sql: String) -> String {
        let mut tx = self.db.owner.begin().await.unwrap();
        let error = tx.execute(AssertSqlSafe(sql)).await.unwrap_err();
        tx.rollback().await.unwrap();
        assert_eq!(self.forced().await, ["tenants"]);
        let left: Option<String> = sqlx::query_scalar("SELECT to_regclass('subscriptions')::text")
            .fetch_one(&self.db.owner)
            .await
            .unwrap();
        assert_eq!(left, None);
        error.to_string()
    }
}

async fn set_tenant(conn: &mut sqlx::PgConnection, tenant: Uuid) {
    sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
        .bind(tenant.to_string())
        .execute(conn)
        .await
        .unwrap();
}

#[tokio::test]
async fn toda_empresa_antiga_ganha_o_gratis() {
    let old = OldCompanies::new().await;
    assert_eq!(old.sizes().await, SIZES);
    migrator().await.run(&old.db.owner).await.unwrap();
    assert_eq!(old.plans().await, old.all_free());
    assert_eq!(old.sizes().await, SIZES);
    assert_eq!(old.forced().await, ["subscriptions", "tenants"]);
    old.db.drop().await;
}

/// Sem suspender o isolamento, a migration não acharia nenhuma empresa, e nada avisaria.
#[tokio::test]
async fn migracao_cega_e_recusada() {
    let old = OldCompanies::new().await;
    let line = "ALTER TABLE tenants NO FORCE ROW LEVEL SECURITY;";
    let error = old.refuses(altered(MIGRATION, line, "")).await;
    assert!(error.contains("não enxerga todas as empresas"), "{error}");
    old.db.drop().await;
}

#[tokio::test]
async fn migracao_incompleta_e_recusada() {
    let old = OldCompanies::new().await;
    let copy = "SELECT id FROM tenants;";
    let error = old
        .refuses(altered(MIGRATION, copy, "SELECT id FROM tenants LIMIT 1;"))
        .await;
    assert!(error.contains("há empresa sem assinatura"), "{error}");
    old.db.drop().await;
}

#[tokio::test]
async fn desfazer_e_refazer() {
    let old = OldCompanies::new().await;
    let granted = async || -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM role_permissions WHERE permission_key = 'billing.manage'",
        )
        .fetch_one(&old.db.owner)
        .await
        .unwrap()
    };
    let migrator = migrator().await;
    for _ in 0..2 {
        migrator.run(&old.db.owner).await.unwrap();
        assert_eq!(old.plans().await, old.all_free());
        assert_eq!(granted().await, 1);

        migrator.undo(&old.db.owner, BEFORE).await.unwrap();
        assert_eq!(granted().await, 0);
        assert_eq!(old.forced().await, ["tenants"]);
        assert_eq!(old.sizes().await, SIZES);
    }
    old.db.drop().await;
}

#[tokio::test]
async fn empresa_nova_nasce_no_gratis() {
    let app = TestApp::new().await;
    let person = app.db.user().await;
    let session = app.session_for(person).await;
    let reply = app
        .post("/v1/tenants", json!({ "name": "Oficina Nova" }))
        .session(&session)
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);

    // Direto no banco, como quem quer que a crie.
    let id = Uuid::now_v7();
    let mut tx = app.db.context(Some(id), None).await;
    sqlx::query("INSERT INTO tenants (id, slug, name) VALUES ($1, $2, 'Teste')")
        .bind(id)
        .bind(format!("teste-{}", id.simple()))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // O isolamento esconde a empresa de quem não diz qual é. A auditoria dos testes, não.
    let created: Uuid = sqlx::query_scalar(
        "SELECT tenant_id FROM audit_logs WHERE action = 'tenant.created' AND actor_user_id = $1",
    )
    .bind(person)
    .fetch_one(&app.db.owner)
    .await
    .unwrap();
    for tenant in [id, created] {
        let mut tx = app.db.context(Some(tenant), None).await;
        let plan: (String, String) =
            sqlx::query_as("SELECT plan_key, provider FROM subscriptions WHERE tenant_id = $1")
                .bind(tenant)
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert_eq!(plan, ("free".to_owned(), "simulated".to_owned()));
    }
}

/// Os planos aprovados, por extenso.
#[tokio::test]
async fn os_tres_planos() {
    let db = TestDb::new().await;
    type Plan = (String, String, String, i32, i32, Option<i32>);
    let plans: Vec<Plan> = sqlx::query_as(
        "SELECT key, name, price_monthly::text, max_members, max_customers, max_proposals_month
         FROM plans ORDER BY position",
    )
    .fetch_all(&db.app)
    .await
    .unwrap();
    let plan = |key: &str, name: &str, price: &str, members, customers, proposals| {
        let (key, name, price) = (key.to_owned(), name.to_owned(), price.to_owned());
        (key, name, price, members, customers, proposals)
    };
    assert_eq!(
        plans,
        [
            plan("free", "Grátis", "0.00", 2, 50, Some(10)),
            plan("professional", "Profissional", "39.00", 5, 1000, Some(100)),
            plan("team", "Equipe", "99.00", 20, 10_000, None),
        ]
    );
}

#[tokio::test]
async fn o_que_a_api_nao_pode() {
    let db = TestDb::new().await;
    let tenant = db.tenant(db.user().await).await;
    let other = Uuid::now_v7();
    let insert = |id: Uuid| {
        format!(
            "INSERT INTO tenants (id, slug, name) VALUES ('{id}', 'teste-{}', 'Teste')",
            id.simple()
        )
    };
    let denied = "42501";
    for (sql, code) in [
        ("DELETE FROM subscriptions".to_owned(), denied),
        ("UPDATE subscriptions SET provider = 'outro'".into(), denied),
        (
            "UPDATE subscriptions SET tenant_id = gen_random_uuid()".into(),
            denied,
        ),
        (
            format!(
                "INSERT INTO subscriptions (tenant_id, plan_key) VALUES ('{}', 'team')",
                tenant.id
            ),
            denied,
        ),
        (insert(other), denied),
        ("UPDATE plans SET max_members = 999".into(), denied),
        ("DELETE FROM plans".into(), denied),
        (
            "INSERT INTO plans VALUES ('livre', 'Livre', 0, 9, 9, NULL, 9)".into(),
            denied,
        ),
        (
            "UPDATE subscriptions SET plan_key = 'outro'".into(),
            "23503",
        ),
        // Só um dos dois; no meio do mês; para o próprio plano.
        (
            "UPDATE subscriptions SET next_plan_key = 'free'".into(),
            "23514",
        ),
        (
            "UPDATE subscriptions SET next_plan_key = 'free', next_plan_on = '2027-02-15'".into(),
            "23514",
        ),
        (
            "UPDATE subscriptions SET next_plan_key = 'team', next_plan_on = '2027-02-01'".into(),
            "23514",
        ),
    ] {
        let mut tx = db.context(Some(tenant.id), None).await;
        let error = tx.execute(AssertSqlSafe(sql.clone())).await.unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some(code), "{sql}: {error}");
    }
    // O RLS recusaria com o mesmo código: aqui, é o privilégio que não existe.
    let mut tx = db.context(Some(tenant.id), None).await;
    let granted: bool = sqlx::query_scalar(
        "SELECT has_column_privilege('subscriptions', 'tenant_id', 'UPDATE')
             OR has_column_privilege('subscriptions', 'plan_key', 'INSERT')",
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert!(!granted);
}

#[tokio::test]
async fn troca_marcada_vale_no_dia() {
    let db = TestDb::new().await;
    for (next, on, expected) in [
        ("'free'", "app_today() + 1", "team"),
        ("'free'", "app_today()", "free"),
        ("'free'", "app_today() - 1", "free"),
        ("NULL", "NULL", "team"),
    ] {
        let plan: String = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT current_plan('team', {next}, {on})"
        )))
        .fetch_one(&db.app)
        .await
        .unwrap();
        assert_eq!(plan, expected, "{on}");
    }
}
