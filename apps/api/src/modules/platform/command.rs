//! Quem administra o Moxeva. Só o comando do servidor chama isto, com a dona das tabelas: as duas
//! roles da API não conseguem.

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::shared::{
    audit::{self, PlatformAction, PlatformEvent},
    error::AppError,
};

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("nenhuma conta usa o e-mail {0}. A pessoa precisa criar a conta antes")]
    NoAccount(String),
    #[error("{0}")]
    App(#[from] AppError),
    #[error("banco de dados: {0}")]
    Database(#[from] sqlx::Error),
}

/// `false` se a pessoa já administrava. Nesse caso, nada é registrado.
pub async fn grant(owner: &PgPool, email: &str) -> Result<bool, CommandError> {
    let mut tx = owner.begin().await?;
    let user_id = account(&mut tx, email).await?;
    let done = sqlx::query!(
        "INSERT INTO platform_admins (user_id) VALUES ($1) ON CONFLICT DO NOTHING",
        user_id,
    )
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() == 0 {
        return Ok(false);
    }
    record(&mut tx, PlatformAction::AdminGranted, user_id).await?;
    tx.commit().await?;
    Ok(true)
}

/// A administração aberta por ela some junto. `false` se a pessoa não administrava.
pub async fn revoke(owner: &PgPool, email: &str) -> Result<bool, CommandError> {
    let mut tx = owner.begin().await?;
    let user_id = account(&mut tx, email).await?;
    let done = sqlx::query!("DELETE FROM platform_admins WHERE user_id = $1", user_id)
        .execute(&mut *tx)
        .await?;
    if done.rows_affected() == 0 {
        return Ok(false);
    }
    record(&mut tx, PlatformAction::AdminRevoked, user_id).await?;
    tx.commit().await?;
    Ok(true)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Administrator {
    pub email: String,
    pub name: String,
    /// Dia e hora em São Paulo, prontos para mostrar.
    pub since: String,
}

/// Do mais antigo para o mais novo.
pub async fn list(owner: &PgPool) -> Result<Vec<Administrator>, CommandError> {
    let admins = sqlx::query_as!(
        Administrator,
        r#"SELECT u.email::text AS "email!", u.name,
                  to_char(a.granted_at AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI')
                    AS "since!"
           FROM platform_admins a JOIN users u ON u.id = a.user_id
           ORDER BY a.granted_at, u.id"#,
    )
    .fetch_all(owner)
    .await?;
    Ok(admins)
}

async fn account(conn: &mut PgConnection, email: &str) -> Result<Uuid, CommandError> {
    let email = email.trim();
    sqlx::query_scalar!("SELECT id FROM users WHERE email = $1::text::citext", email,)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| CommandError::NoAccount(email.to_owned()))
}

/// A dona das tabelas não grava na auditoria: assume a role da administração até o fim da transação.
async fn record(
    conn: &mut PgConnection,
    action: PlatformAction,
    user_id: Uuid,
) -> Result<(), CommandError> {
    sqlx::query!("SET LOCAL ROLE app_admin")
        .execute(&mut *conn)
        .await?;
    let event = PlatformEvent {
        action,
        actor: None,
        entity: Some(("user", user_id)),
        changes: None,
    };
    Ok(audit::record_platform(conn, None, event).await?)
}
