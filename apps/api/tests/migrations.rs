//! Testes das migrations contra um PostgreSQL real.
//!
//! `#[sqlx::test]` cria um banco efêmero por teste e aplica as migrations.
//! Requer `DATABASE_URL` apontando para uma role com CREATEDB (em dev: app_owner,
//! ver database/init/02-dev-only.sql).

use sqlx::{Acquire, PgPool};
use uuid::Uuid;

#[sqlx::test(migrations = "../../database/migrations")]
async fn sem_contexto_o_tenant_atual_e_nulo(pool: PgPool) -> sqlx::Result<()> {
    let tenant: Option<Uuid> = sqlx::query_scalar("SELECT app_current_tenant()")
        .fetch_one(&pool)
        .await?;
    assert_eq!(tenant, None);
    Ok(())
}

#[sqlx::test(migrations = "../../database/migrations")]
async fn contexto_de_tenant_vale_so_dentro_da_transacao(pool: PgPool) -> sqlx::Result<()> {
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

#[sqlx::test(migrations = "../../database/migrations")]
async fn extensoes_necessarias_estao_instaladas(pool: PgPool) -> sqlx::Result<()> {
    let installed: Vec<String> =
        sqlx::query_scalar("SELECT extname::text FROM pg_extension ORDER BY extname")
            .fetch_all(&pool)
            .await?;
    assert!(installed.iter().any(|name| name == "citext"));
    assert!(installed.iter().any(|name| name == "pg_trgm"));
    Ok(())
}
