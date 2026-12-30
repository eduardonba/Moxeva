//! O histórico do orçamento em tabela própria: a cópia feita pela migration e as regras do banco.
use std::path::Path;

use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::{
    AssertSqlSafe, Executor, PgPool,
    migrate::{MigrateDatabase, Migrator},
    postgres::PgPoolOptions,
    types::time::OffsetDateTime,
};
use uuid::Uuid;

use crate::{
    budget_preview::off,
    budgets::{Desk, content, id, three_items},
    common::{
        MIGRATIONS, app::TestApp, database_url, options, prepared_pool, sqlstate, unaudited_pool,
    },
    customers::with,
};

const BEFORE: i64 = 20_261_227_000_001;
const MIGRATION: &str = "20261230000001_audit.up.sql";
const DENIED: Option<&str> = Some("42501");

/// Como o histórico era lido: da auditoria. `$1` é o orçamento.
const FROM_AUDIT: &str = "SELECT a.id, a.action, u.name, a.changes::text, a.created_at
     FROM audit_logs a LEFT JOIN users u ON u.id = a.actor_user_id
     WHERE a.entity_type = 'budget' AND a.entity_id = $1
       AND a.action IN ('budget.created', 'budget.updated', 'budget.archived', 'budget.restored')
     ORDER BY a.created_at DESC, a.id DESC";
const FROM_EVENTS: &str = "SELECT e.id, 'budget.' || e.type, u.name, e.changes::text, e.created_at
     FROM budget_events e LEFT JOIN users u ON u.id = e.actor_user_id
     WHERE e.budget_id = $1
     ORDER BY e.created_at DESC, e.id DESC";

/// Identificador, ação, quem fez, o que mudou e quando.
type Line = (Uuid, String, Option<String>, Option<String>, OffsetDateTime);

/// Um banco só deste teste, parado na versão anterior. O `app_test` não serve: já está migrado, e
/// nele a dona lê a auditoria.
struct OldDatabase {
    url: String,
    owner: PgPool,
    app: PgPool,
    /// Empresa e orçamento.
    budgets: Vec<(Uuid, Uuid)>,
}

impl OldDatabase {
    async fn new() -> Self {
        let name = format!("app_migracao_{}", Uuid::now_v7().simple());
        let url = database_url(&name);
        sqlx::Postgres::create_database(&url).await.unwrap();
        let options = options().database(&name);
        let owner = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(options.clone());
        migrator().await.run_to(BEFORE, &owner).await.unwrap();
        let mut database = Self {
            url,
            owner,
            app: prepared_pool(options, 1, "SET ROLE app_user"),
            budgets: Vec::new(),
        };
        for name in ["Ana", "Caio"] {
            database.company(name).await;
        }
        database
    }

    /// Uma empresa com 13 orçamentos, um deles já excluído. Há eventos no mesmo instante, para o
    /// desempate contar, e de alguém que não existe mais.
    async fn company(&mut self, person: &str) {
        let tenant = Uuid::now_v7();
        let mut tx = self.app.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
            .bind(tenant.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let script = format!(
            r#"
            INSERT INTO users (id, email, name, password_hash)
              VALUES ('{person_id}', '{person_id}@teste.example', '{person}', 'x');
            INSERT INTO tenants (id, slug, name) VALUES ('{tenant}', 'teste-{person_id}', 'Teste');
            INSERT INTO customers (id, tenant_id, kind, name, search_text)
              VALUES ('{person_id}', '{tenant}', 'person', 'Cliente', 'cliente');
            INSERT INTO budgets (id, tenant_id, number, customer_id, title, search_text)
              SELECT gen_random_uuid(), '{tenant}', n, '{person_id}', 'Título', 'titulo'
              FROM generate_series(1, 13) n;
            INSERT INTO audit_logs
                (id, tenant_id, actor_user_id, action, entity_type, entity_id, changes, created_at)
              SELECT gen_random_uuid(), '{tenant}',
                CASE WHEN event.by_someone_else THEN gen_random_uuid() ELSE '{person_id}' END,
                'budget.' || event.action, 'budget', b.id, event.changes,
                now() - interval '30 days' + event.hours * interval '1 hour'
              FROM budgets b CROSS JOIN (VALUES
                ('created', '{{"number": 1, "copied_from": 7, "total": "9.00"}}'::jsonb, 0, false),
                ('updated', '{{"fields": ["title"]}}', 1, false),
                ('updated', '{{"fields": ["items"], "total": {{"from": "0.00", "to": "74.03"}}}}',
                 1, true),
                ('updated', '{{"fields": ["notes"], "algo_antigo": [1, null]}}', 1, false),
                ('archived', NULL, 2, false),
                ('restored', NULL, 2, false),
                ('exported', '{{"number": 1}}', 3, false)
              ) AS event (action, changes, hours, by_someone_else);
            INSERT INTO audit_logs (id, tenant_id, actor_user_id, action, entity_type, entity_id)
              SELECT gen_random_uuid(), '{tenant}', '{person_id}', 'budget.deleted', 'budget', id
              FROM budgets WHERE number = 13;
            DELETE FROM budgets WHERE number = 13;
            "#,
            person_id = Uuid::now_v7(),
        );
        tx.execute(AssertSqlSafe(script)).await.unwrap();
        let budgets: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM budgets ORDER BY number")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert_eq!(budgets.len(), 12);
        self.budgets
            .extend(budgets.into_iter().map(|budget| (tenant, budget)));
    }

    /// Como a API faz: nos dois lugares, na mesma transação.
    async fn archive_all(&self) {
        for (tenant, budget) in &self.budgets {
            let mut tx = self.app.begin().await.unwrap();
            let script = format!(
                "SELECT set_config('app.tenant_id', '{tenant}', true);
                 INSERT INTO audit_logs
                     (id, tenant_id, actor_user_id, action, entity_type, entity_id)
                   SELECT gen_random_uuid(), '{tenant}', id, 'budget.archived', 'budget', '{budget}'
                   FROM users LIMIT 1;
                 INSERT INTO budget_events (id, tenant_id, budget_id, type, actor_user_id)
                   SELECT gen_random_uuid(), '{tenant}', '{budget}', 'archived', id
                   FROM users LIMIT 1;"
            );
            tx.execute(AssertSqlSafe(script)).await.unwrap();
            tx.commit().await.unwrap();
        }
    }

    /// O histórico de cada orçamento, lido como a API lê: no contexto da empresa.
    async fn history(&self, sql: &'static str) -> Vec<Vec<Line>> {
        let mut all = Vec::new();
        for (tenant, budget) in &self.budgets {
            let mut tx = self.app.begin().await.unwrap();
            sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
                .bind(tenant.to_string())
                .execute(&mut *tx)
                .await
                .unwrap();
            all.push(
                sqlx::query_as(sql)
                    .bind(budget)
                    .fetch_all(&mut *tx)
                    .await
                    .unwrap(),
            );
        }
        all
    }

    /// Tabelas em que nem a dona escapa do isolamento.
    async fn forced(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT relname::text FROM pg_class
             WHERE relname IN ('audit_logs', 'budgets', 'budget_events')
               AND relrowsecurity AND relforcerowsecurity ORDER BY 1",
        )
        .fetch_all(&self.owner)
        .await
        .unwrap()
    }

    async fn audit_indexes(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT indexname::text FROM pg_indexes WHERE tablename = 'audit_logs' ORDER BY 1",
        )
        .fetch_all(&self.owner)
        .await
        .unwrap()
    }

    /// Aplica a migration alterada e devolve o erro. Nada pode ter sobrado dela.
    async fn refuses(&self, sql: String) -> String {
        let mut tx = self.owner.begin().await.unwrap();
        let error = tx.execute(AssertSqlSafe(sql)).await.unwrap_err();
        tx.rollback().await.unwrap();
        assert_eq!(self.forced().await, ["audit_logs", "budgets"]);
        error.to_string()
    }

    async fn drop(self) {
        self.app.close().await;
        self.owner.close().await;
        sqlx::Postgres::drop_database(&self.url).await.unwrap();
    }
}

async fn migrator() -> Migrator {
    Migrator::new(Path::new(MIGRATIONS)).await.unwrap()
}

fn migration() -> String {
    std::fs::read_to_string(Path::new(MIGRATIONS).join(MIGRATION)).unwrap()
}

/// Troca um trecho que precisa existir uma vez só: se a migration mudar, o teste avisa.
fn altered(from: &str, to: &str) -> String {
    let sql = migration();
    assert_eq!(sql.matches(from).count(), 1, "{from}");
    sql.replace(from, to)
}

#[tokio::test]
async fn a_migration_copia_o_historico_igual() {
    let database = OldDatabase::new().await;
    let before = database.history(FROM_AUDIT).await;
    assert_eq!(before.len(), 24);
    assert!(before.iter().all(|events| events.len() == 6));

    migrator().await.run(&database.owner).await.unwrap();

    assert_eq!(database.history(FROM_EVENTS).await, before);
    // A auditoria continua completa.
    assert_eq!(database.history(FROM_AUDIT).await, before);
    assert_eq!(
        database.forced().await,
        ["audit_logs", "budget_events", "budgets"]
    );
    database.drop().await;
}

#[tokio::test]
async fn copia_errada_desfaz_tudo() {
    let database = OldDatabase::new().await;
    let copy = "a.actor_user_id, a.changes, a.created_at\nFROM audit_logs a\nJOIN";
    for wrong in [
        "a.actor_user_id, NULL, a.created_at\nFROM audit_logs a\nJOIN",
        "a.actor_user_id, a.changes, a.created_at + interval '1 us'\nFROM audit_logs a\nJOIN",
        "NULL, a.changes, a.created_at\nFROM audit_logs a\nJOIN",
    ] {
        let error = database.refuses(altered(copy, wrong)).await;
        assert!(error.contains("difere do original"), "{wrong}: {error}");
    }
    database.drop().await;
}

/// Sem suspender o isolamento, a cópia não acharia nenhum evento, e nada avisaria.
#[tokio::test]
async fn copia_cega_e_recusada() {
    let database = OldDatabase::new().await;
    for table in ["audit_logs", "budgets"] {
        let line = format!("ALTER TABLE {table} NO FORCE ROW LEVEL SECURITY;");
        let error = database.refuses(altered(&line, "")).await;
        assert!(error.contains("não enxerga todas as empresas"), "{error}");
    }
    database.drop().await;
}

#[tokio::test]
async fn desfazer_devolve_a_leitura_antiga() {
    let database = OldDatabase::new().await;
    let before = database.history(FROM_AUDIT).await;
    let indexes = database.audit_indexes().await;
    let migrator = migrator().await;
    migrator.run(&database.owner).await.unwrap();
    assert_ne!(database.audit_indexes().await, indexes);
    // O que a API gravou depois da mudança também não se perde.
    database.archive_all().await;
    let before = {
        let after = database.history(FROM_AUDIT).await;
        assert!(
            after
                .iter()
                .zip(&before)
                .all(|(a, b)| a.len() == b.len() + 1)
        );
        after
    };

    migrator.undo(&database.owner, BEFORE).await.unwrap();
    assert_eq!(database.history(FROM_AUDIT).await, before);
    assert_eq!(database.audit_indexes().await, indexes);

    // Refazer dá no mesmo.
    migrator.run(&database.owner).await.unwrap();
    assert_eq!(database.history(FROM_EVENTS).await, before);
    database.drop().await;
}

/// Os eventos de um orçamento, sem o identificador, que é próprio de cada tabela.
async fn lines(desk: &Desk, sql: &'static str, budget: &str) -> Vec<Line> {
    let mut tx = desk.app.db.context(Some(desk.tenant.id), None).await;
    let mut lines: Vec<Line> = sqlx::query_as(sql)
        .bind(budget.parse::<Uuid>().unwrap())
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    for line in &mut lines {
        line.0 = Uuid::nil();
    }
    lines
}

/// O que a API grava daqui em diante segue o mesmo formato do que foi copiado.
#[tokio::test]
async fn historico_igual_ao_da_auditoria() {
    let desk = Desk::new().await;
    let budget = desk.budget("Reforma").await;
    let budget = desk
        .save(&budget, with(content(&budget), "title", "Outro"))
        .await;
    let data = with(content(&budget), "items", three_items());
    desk.save(&budget, with(data, "discount", off("percent", "7.5")))
        .await;
    desk.act(&budget, "archive").await;
    desk.act(&budget, "restore").await;
    let copy = desk.act(&budget, "duplicate").await.body;

    for (budget, count) in [(id(&budget), 5), (id(&copy), 1)] {
        let events = lines(&desk, FROM_EVENTS, budget).await;
        assert_eq!(events.len(), count);
        assert_eq!(events, lines(&desk, FROM_AUDIT, budget).await);
    }
}

#[tokio::test]
async fn historico_nao_depende_da_auditoria() {
    let desk = Desk::new().await;
    let budget = desk.budget("Reforma").await;
    desk.act(&budget, "archive").await;
    desk.app.db.break_audit().await;
    let blind = TestApp::with(|state| state.db = unaudited_pool()).await;
    let path = format!("/v1/t/{}/budgets/{}/history", desk.tenant.slug, id(&budget));
    let reply = blind.get(&path).session(&desk.ana.session).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body["total"], 2);
    assert_eq!(reply.body["items"][0]["action"], "archived");
}

/// Uma mudança fica nos dois lugares ou não acontece.
#[tokio::test]
async fn historico_e_auditoria_andam_juntos() {
    let desk = Desk::new().await;
    let budget = desk.budget("Reforma").await;
    desk.app.db.break_audit().await;
    desk.app
        .db
        .owner
        .execute(
            "CREATE SCHEMA IF NOT EXISTS sem_historico;
             CREATE TABLE IF NOT EXISTS sem_historico.budget_events ();
             GRANT USAGE ON SCHEMA sem_historico TO app_user",
        )
        .await
        .unwrap();
    let no_history = prepared_pool(
        options(),
        3,
        "SET ROLE app_user; SET search_path = sem_historico, public",
    );
    let audited = desk.audited_budgets().await;
    let events = lines(&desk, FROM_EVENTS, id(&budget)).await;

    let one = format!("/v1/t/{}/budgets/{}", desk.tenant.slug, id(&budget));
    let update = json!({ "revision": 1, "budget": with(content(&budget), "title", "Outro") });
    for pool in [unaudited_pool(), no_history] {
        let broken = TestApp::with(|state| state.db = pool).await;
        for (method, path, body) in [
            (
                Method::POST,
                format!("/v1/t/{}/budgets", desk.tenant.slug),
                Some(desk.heading("Novo")),
            ),
            (Method::PUT, one.clone(), Some(update.clone())),
            (Method::POST, format!("{one}/archive"), None),
        ] {
            let reply = broken
                .call(method, &path, body)
                .session(&desk.ana.session)
                .await;
            assert_eq!(reply.problem(), (500, "internal-error"), "{path}");
        }
    }
    assert_eq!(desk.read(&budget).await, budget);
    assert_eq!(desk.get("/budgets").await.body["total"], 1);
    assert_eq!(desk.audited_budgets().await, audited);
    assert_eq!(lines(&desk, FROM_EVENTS, id(&budget)).await, events);
}

async fn count(desk: &Desk) -> i64 {
    let mut tx = desk.app.db.context(Some(desk.tenant.id), None).await;
    sqlx::query_scalar("SELECT count(*) FROM budget_events")
        .fetch_one(&mut *tx)
        .await
        .unwrap()
}

#[tokio::test]
async fn so_quatro_acoes_entram_no_historico() {
    let desk = Desk::new().await;
    let budget = desk.budget("Reforma").await;
    let pdf = desk.get(&format!("/budgets/{}/pdf", id(&budget))).await;
    assert_eq!(pdf.status, StatusCode::OK);
    assert_eq!(count(&desk).await, 1);
    desk.delete(&format!("/budgets/{}", id(&budget))).await;
    assert_eq!(count(&desk).await, 0);
    let actions: Vec<_> = desk.audited_budgets().await;
    let actions: Vec<_> = actions.iter().map(|(action, _)| action.as_str()).collect();
    assert_eq!(
        actions,
        ["budget.created", "budget.exported", "budget.deleted"]
    );
}

#[tokio::test]
async fn excluir_orcamento_leva_o_historico() {
    let desk = Desk::new().await;
    let budget = desk.budget("Um").await;
    let other = desk.budget("Outro").await;
    for budget in [&budget, &other] {
        desk.act(budget, "archive").await;
    }
    let kept = lines(&desk, FROM_EVENTS, id(&other)).await;
    assert_eq!(count(&desk).await, 4);
    let reply = desk.delete(&format!("/budgets/{}", id(&budget))).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(lines(&desk, FROM_EVENTS, id(&budget)).await, []);
    assert_eq!(lines(&desk, FROM_EVENTS, id(&other)).await, kept);
}

#[tokio::test]
async fn evento_nao_muda_nem_sai_sozinho() {
    let desk = Desk::new().await;
    desk.budget("Reforma").await;
    let changes = [
        "UPDATE budget_events SET type = 'archived'",
        "DELETE FROM budget_events",
    ];
    for sql in changes {
        let mut tx = desk.app.db.context(Some(desk.tenant.id), None).await;
        let error = tx.execute(sql).await.unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), DENIED, "{sql}");
    }
    // A dona das tabelas tem o privilégio. Quem recusa é o gatilho.
    for sql in changes.into_iter().chain(["TRUNCATE budget_events"]) {
        let error = desk.app.db.owner.execute(sql).await.unwrap_err();
        let message = error.to_string();
        assert!(message.contains("aceita apenas inserção"), "{message}");
    }
    assert_eq!(count(&desk).await, 1);
}

#[tokio::test]
async fn evento_tem_autor() {
    let desk = Desk::new().await;
    let budget = desk.budget("Reforma").await;
    let mut tx = desk.app.db.context(Some(desk.tenant.id), None).await;
    let error = sqlx::query(
        "INSERT INTO budget_events (id, tenant_id, budget_id, type)
         VALUES (gen_random_uuid(), $1, $2, 'updated')",
    )
    .bind(desk.tenant.id)
    .bind(id(&budget).parse::<Uuid>().unwrap())
    .execute(&mut *tx)
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), DENIED);
}
