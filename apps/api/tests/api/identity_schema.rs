//! Regras garantidas pelo próprio banco para contas, sessões, tokens e auditoria.
use crate::common::{TestDb, sqlstate, unique_email};
use sqlx::PgPool;
use uuid::Uuid;

async fn insert_user(pool: &PgPool, email: &str) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO users (id, email, name, password_hash) VALUES ($1, $2, 'Ana', 'x')")
        .bind(id)
        .bind(email)
        .execute(pool)
        .await?;
    Ok(id)
}

async fn insert_account_event(pool: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO audit_logs (id, action) VALUES ($1, 'auth.login')")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    id
}

#[tokio::test]
async fn app_user_e_a_role_dos_testes() {
    let db = TestDb::new().await;
    let role: String = sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(&db.app)
        .await
        .unwrap();
    assert_eq!(role, "app_user");
}

#[tokio::test]
async fn email_e_unico_sem_diferenciar_maiusculas() {
    let db = TestDb::new().await;
    let email = unique_email("ana");
    insert_user(&db.app, &email).await.unwrap();
    let error = insert_user(&db.app, &email.to_uppercase())
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23505"));
}

#[tokio::test]
async fn token_exige_email_ou_usuario_conforme_a_finalidade() {
    let db = TestDb::new().await;
    let user = insert_user(&db.app, &unique_email("token")).await.unwrap();
    let insert = "INSERT INTO auth_tokens (id, purpose, email, user_id, token_hash, expires_at)
                  VALUES ($1, $2, $3, $4, sha256($1::text::bytea), now() + interval '1 hour')";

    for (purpose, email, user_id) in [
        ("signup", None, Some(user)),
        ("password_reset", Some("a@x.example"), None),
        ("signup", None, None),
    ] {
        let error = sqlx::query(insert)
            .bind(Uuid::now_v7())
            .bind(purpose)
            .bind(email)
            .bind(user_id)
            .execute(&db.app)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some("23514"), "{purpose}");
    }
}

#[tokio::test]
async fn app_user_nao_altera_nem_apaga_auditoria() {
    let db = TestDb::new().await;
    insert_account_event(&db.app).await;
    for statement in [
        "UPDATE audit_logs SET action = 'x'",
        "DELETE FROM audit_logs",
    ] {
        let error = sqlx::query(statement).execute(&db.app).await.unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some("42501"), "{statement}");
    }
}

#[tokio::test]
async fn dono_da_tabela_tambem_nao_altera_auditoria() {
    let db = TestDb::new().await;
    insert_account_event(&db.app).await;
    for statement in [
        "UPDATE audit_logs SET action = 'x'",
        "DELETE FROM audit_logs",
        "TRUNCATE audit_logs",
    ] {
        let mut tx = db.owner.begin().await.unwrap();
        let error = sqlx::query(statement).execute(&mut *tx).await.unwrap_err();
        assert!(
            error.to_string().contains("apenas inserção"),
            "{statement}: {error}"
        );
        tx.rollback().await.unwrap();
    }
}

#[tokio::test]
async fn auditoria_de_conta_e_gravada_mas_nao_lida() {
    let db = TestDb::new().await;
    let id = insert_account_event(&db.app).await;
    let count = "SELECT count(*) FROM audit_logs WHERE id = $1";
    let seen_by_app: i64 = sqlx::query_scalar(count)
        .bind(id)
        .fetch_one(&db.app)
        .await
        .unwrap();
    let seen_by_owner: i64 = sqlx::query_scalar(count)
        .bind(id)
        .fetch_one(&db.owner)
        .await
        .unwrap();
    assert_eq!((seen_by_app, seen_by_owner), (0, 1));
}

/// Uma tabela nova com dados de empresa não pode nascer sem RLS por esquecimento.
#[tokio::test]
async fn tabela_sem_rls_precisa_estar_na_lista() {
    const WITHOUT_RLS: [&str; 7] = [
        "auth_tokens",
        "permissions",
        "plans",
        "role_permissions",
        "roles",
        "user_sessions",
        "users",
    ];
    let db = TestDb::new().await;
    let unprotected: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text
         FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
         WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p')
           AND NOT (c.relrowsecurity AND c.relforcerowsecurity)
           AND (has_table_privilege('app_user', c.oid, 'SELECT, INSERT, UPDATE, DELETE')
                OR EXISTS (SELECT 1 FROM pg_attribute a
                           WHERE a.attrelid = c.oid AND a.attname = 'tenant_id'))
         ORDER BY 1",
    )
    .fetch_all(&db.owner)
    .await
    .unwrap();
    assert_eq!(unprotected, WITHOUT_RLS);
}
