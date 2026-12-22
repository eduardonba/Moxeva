use sqlx::PgExecutor;
use uuid::Uuid;

use super::dto::SessionInfo;
use crate::shared::error::AppError;

pub async fn rename(db: impl PgExecutor<'_>, user_id: Uuid, name: &str) -> Result<(), AppError> {
    sqlx::query!("UPDATE users SET name = $2 WHERE id = $1", user_id, name)
        .execute(db)
        .await?;
    Ok(())
}

/// Sessões válidas da pessoa, com a atual primeiro. Mostra no máximo 100.
pub async fn list_sessions(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    current: Uuid,
) -> Result<Vec<SessionInfo>, AppError> {
    let sessions = sqlx::query_as!(
        SessionInfo,
        r#"SELECT id, host(ip) AS "ip!", user_agent, created_at, last_seen_at,
                  id = $2 AS "current!"
           FROM user_sessions
           WHERE user_id = $1 AND idle_expires_at > now() AND absolute_expires_at > now()
           ORDER BY id = $2 DESC, last_seen_at DESC
           LIMIT 100"#,
        user_id,
        current,
    )
    .fetch_all(db)
    .await?;
    Ok(sessions)
}

/// `false` se a sessão não existe ou é de outra pessoa.
pub async fn delete_session(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    session_id: Uuid,
) -> Result<bool, AppError> {
    let deleted = sqlx::query!(
        "DELETE FROM user_sessions WHERE id = $1 AND user_id = $2",
        session_id,
        user_id,
    )
    .execute(db)
    .await?;
    Ok(deleted.rows_affected() == 1)
}

pub async fn delete_other_sessions(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    current: Uuid,
) -> Result<u64, AppError> {
    let deleted = sqlx::query!(
        "DELETE FROM user_sessions WHERE user_id = $1 AND id <> $2",
        user_id,
        current,
    )
    .execute(db)
    .await?;
    Ok(deleted.rows_affected())
}
