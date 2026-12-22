//! Testes da fundação do banco (extensões e contexto de tenant) contra um PostgreSQL real.

use crate::common::TestDb;
use sqlx::Acquire;
use uuid::Uuid;

#[tokio::test]
async fn sem_contexto_o_tenant_atual_e_nulo() -> sqlx::Result<()> {
    let pool = TestDb::new().await.app;
    let tenant: Option<Uuid> = sqlx::query_scalar("SELECT app_current_tenant()")
        .fetch_one(&pool)
        .await?;
    assert_eq!(tenant, None);
    Ok(())
}

#[tokio::test]
async fn contexto_de_tenant_vale_so_dentro_da_transacao() -> sqlx::Result<()> {
    let pool = TestDb::new().await.app;
    let expected = Uuid::now_v7();
    let mut conn = pool.acquire().await?;

    let mut tx = conn.begin().await?;
    sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
        .bind(expected.to_string())
        .execute(&mut *tx)
        .await?;
    let inside: Option<Uuid> = sqlx::query_scalar("SELECT app_current_tenant()")
        .fetch_one(&mut *tx)
        .await?;
    assert_eq!(inside, Some(expected));
    tx.commit().await?;

    // Na mesma conexão, depois do commit, a variável volta como string vazia.
    // app_current_tenant() precisa tratar isso como "sem contexto" (NULL), e não falhar.
    let after: Option<Uuid> = sqlx::query_scalar("SELECT app_current_tenant()")
        .fetch_one(&mut *conn)
        .await?;
    assert_eq!(after, None);
    Ok(())
}

#[tokio::test]
async fn extensoes_necessarias_estao_instaladas() -> sqlx::Result<()> {
    let pool = TestDb::new().await.app;
    let installed: Vec<String> =
        sqlx::query_scalar("SELECT extname::text FROM pg_extension ORDER BY extname")
            .fetch_all(&pool)
            .await?;
    assert!(installed.iter().any(|name| name == "citext"));
    assert!(installed.iter().any(|name| name == "pg_trgm"));
    Ok(())
}
