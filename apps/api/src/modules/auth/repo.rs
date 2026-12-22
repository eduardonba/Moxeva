//! Consultas de contas e links. `email::text` porque o tipo da coluna (`citext`) ignora
//! maiúsculas, mas o Rust trabalha com `String`.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::shared::error::AppError;

pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub password_hash: String,
}

pub async fn find_account(
    db: impl PgExecutor<'_>,
    email: &str,
) -> Result<Option<Account>, AppError> {
    let account = sqlx::query_as!(
        Account,
        r#"SELECT id, name, email::text AS "email!", password_hash
           FROM users WHERE email = $1::text::citext"#,
        email,
    )
    .fetch_optional(db)
    .await?;
    Ok(account)
}

/// `None` se o e-mail já tem conta.
pub async fn insert_account(
    db: impl PgExecutor<'_>,
    name: &str,
    email: &str,
    password_hash: &str,
) -> Result<Option<Uuid>, AppError> {
    let id = sqlx::query_scalar!(
        "INSERT INTO users (id, email, name, password_hash)
         VALUES ($1, $2::text::citext, $3, $4)
         ON CONFLICT (email) DO NOTHING RETURNING id",
        Uuid::now_v7(),
        email,
        name,
        password_hash,
    )
    .fetch_optional(db)
    .await?;
    Ok(id)
}

/// Troca a senha só se o hash ainda for o que foi conferido. Protege contra duas mudanças ao
/// mesmo tempo.
pub async fn change_password(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    verified_hash: &str,
    new_hash: &str,
) -> Result<bool, AppError> {
    let updated = sqlx::query!(
        "UPDATE users SET password_hash = $3, password_changed_at = now()
         WHERE id = $1 AND password_hash = $2",
        user_id,
        verified_hash,
        new_hash,
    )
    .execute(db)
    .await?;
    Ok(updated.rows_affected() == 1)
}

/// Confirma, travando a linha, que a senha conferida ainda vale e atualiza o hash se os
/// parâmetros mudaram. Sem isso, um login iniciado antes de uma redefinição criaria uma sessão
/// depois que ela encerrou todas.
pub async fn confirm_password(
    conn: &mut PgConnection,
    user_id: Uuid,
    verified_hash: &str,
    upgraded_hash: Option<&str>,
) -> Result<bool, AppError> {
    let current = sqlx::query_scalar!(
        "SELECT id FROM users WHERE id = $1 AND password_hash = $2 FOR UPDATE",
        user_id,
        verified_hash,
    )
    .fetch_optional(&mut *conn)
    .await?;
    if current.is_none() {
        return Ok(false);
    }
    if let Some(hash) = upgraded_hash {
        sqlx::query!(
            "UPDATE users SET password_hash = $2 WHERE id = $1",
            user_id,
            hash,
        )
        .execute(conn)
        .await?;
    }
    Ok(true)
}

/// Links de cadastro: guardam o e-mail, porque a conta ainda não existe.
pub mod signup_link {
    use super::{AppError, PgConnection, PgExecutor, Uuid};

    /// Um link novo invalida os anteriores do mesmo e-mail.
    pub async fn replace(
        conn: &mut PgConnection,
        email: &str,
        hash: &[u8; 32],
    ) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE auth_tokens SET used_at = now()
             WHERE purpose = 'signup' AND email = $1::text::citext AND used_at IS NULL",
            email,
        )
        .execute(&mut *conn)
        .await?;
        sqlx::query!(
            "INSERT INTO auth_tokens (id, purpose, email, token_hash, expires_at)
             VALUES ($1, 'signup', $2::text::citext, $3, now() + interval '24 hours')",
            Uuid::now_v7(),
            email,
            hash.as_slice(),
        )
        .execute(conn)
        .await?;
        Ok(())
    }

    /// E-mail do link, sem gastá-lo.
    pub async fn peek(
        db: impl PgExecutor<'_>,
        hash: &[u8; 32],
    ) -> Result<Option<String>, AppError> {
        let email = sqlx::query_scalar!(
            r#"SELECT email::text AS "email!" FROM auth_tokens
               WHERE token_hash = $1 AND purpose = 'signup'
                 AND used_at IS NULL AND expires_at > now()"#,
            hash.as_slice(),
        )
        .fetch_optional(db)
        .await?;
        Ok(email)
    }

    /// Gasta o link. De dois pedidos simultâneos, só um recebe o e-mail de volta.
    pub async fn consume(
        db: impl PgExecutor<'_>,
        hash: &[u8; 32],
    ) -> Result<Option<String>, AppError> {
        let email = sqlx::query_scalar!(
            r#"UPDATE auth_tokens SET used_at = now()
               WHERE token_hash = $1 AND purpose = 'signup'
                 AND used_at IS NULL AND expires_at > now()
               RETURNING email::text AS "email!""#,
            hash.as_slice(),
        )
        .fetch_optional(db)
        .await?;
        Ok(email)
    }
}

/// Links de recuperação: pertencem a uma conta.
pub mod reset_link {
    use super::{Account, AppError, PgConnection, PgExecutor, Uuid};

    /// Um link novo invalida os anteriores da mesma conta.
    pub async fn replace(
        conn: &mut PgConnection,
        user_id: Uuid,
        hash: &[u8; 32],
    ) -> Result<(), AppError> {
        invalidate_all(&mut *conn, user_id).await?;
        sqlx::query!(
            "INSERT INTO auth_tokens (id, purpose, user_id, token_hash, expires_at)
             VALUES ($1, 'password_reset', $2, $3, now() + interval '30 minutes')",
            Uuid::now_v7(),
            user_id,
            hash.as_slice(),
        )
        .execute(conn)
        .await?;
        Ok(())
    }

    pub async fn invalidate_all(db: impl PgExecutor<'_>, user_id: Uuid) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE auth_tokens SET used_at = now() WHERE user_id = $1 AND used_at IS NULL",
            user_id,
        )
        .execute(db)
        .await?;
        Ok(())
    }

    /// Conta do link, sem gastá-lo.
    pub async fn peek(
        db: impl PgExecutor<'_>,
        hash: &[u8; 32],
    ) -> Result<Option<Account>, AppError> {
        let account = sqlx::query_as!(
            Account,
            r#"SELECT u.id, u.name, u.email::text AS "email!", u.password_hash
               FROM auth_tokens t JOIN users u ON u.id = t.user_id
               WHERE t.token_hash = $1 AND t.purpose = 'password_reset'
                 AND t.used_at IS NULL AND t.expires_at > now()"#,
            hash.as_slice(),
        )
        .fetch_optional(db)
        .await?;
        Ok(account)
    }

    /// Gasta o link. De dois pedidos simultâneos, só um recebe `true`.
    pub async fn consume(db: impl PgExecutor<'_>, hash: &[u8; 32]) -> Result<bool, AppError> {
        let updated = sqlx::query!(
            "UPDATE auth_tokens SET used_at = now()
             WHERE token_hash = $1 AND purpose = 'password_reset'
               AND used_at IS NULL AND expires_at > now()",
            hash.as_slice(),
        )
        .execute(db)
        .await?;
        Ok(updated.rows_affected() == 1)
    }
}
