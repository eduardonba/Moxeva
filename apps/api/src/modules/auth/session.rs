//! Sessões: criação, cookie, renovação, encerramento e limpeza.

use axum::http::{HeaderMap, HeaderValue, header};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::shared::{error::AppError, request::RequestContext, token::Token};

/// O prefixo `__Host-` faz o navegador exigir `Secure`, `Path=/` e nenhum `Domain`.
pub(crate) const COOKIE: &str = "__Host-sid";
const MAX_AGE_SECS: u32 = 30 * 24 * 60 * 60;

/// Cria a sessão: vence com 7 dias sem uso ou 30 dias no total.
pub async fn create(
    conn: &mut PgConnection,
    user_id: Uuid,
    context: &RequestContext,
) -> Result<Token, AppError> {
    let token = Token::generate()?;
    let token_hash = token.hash();
    sqlx::query!(
        "INSERT INTO user_sessions
           (id, user_id, token_hash, idle_expires_at, absolute_expires_at, ip, user_agent)
         VALUES ($1, $2, $3, now() + interval '7 days', now() + interval '30 days',
                 $4::text::inet, $5)",
        Uuid::now_v7(),
        user_id,
        token_hash.as_slice(),
        context.ip.to_string(),
        context.user_agent.as_deref(),
    )
    .execute(conn)
    .await?;
    Ok(token)
}

/// Registra o uso e adia o vencimento, sem passar do limite total.
pub async fn renew(db: &PgPool, session_id: Uuid) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE user_sessions
         SET last_seen_at = now(),
             idle_expires_at = LEAST(now() + interval '7 days', absolute_expires_at)
         WHERE id = $1",
        session_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Troca o token, e o cookie antigo para de valer. A sessão continua a mesma, com os mesmos
/// vencimentos.
pub async fn rotate(conn: &mut PgConnection, session_id: Uuid) -> Result<Token, AppError> {
    let token = Token::generate()?;
    let token_hash = token.hash();
    let rotated = sqlx::query!(
        "UPDATE user_sessions SET token_hash = $2 WHERE id = $1",
        session_id,
        token_hash.as_slice(),
    )
    .execute(conn)
    .await?;
    // Encerrada em outro dispositivo durante esta requisição.
    if rotated.rows_affected() == 0 {
        return Err(AppError::Unauthenticated);
    }
    Ok(token)
}

/// Encerra a sessão do token e devolve de quem ela era.
pub async fn revoke_token(
    conn: &mut PgConnection,
    token: &Token,
) -> Result<Option<(Uuid, Uuid)>, AppError> {
    let token_hash = token.hash();
    let revoked = sqlx::query!(
        "DELETE FROM user_sessions WHERE token_hash = $1 RETURNING id, user_id",
        token_hash.as_slice(),
    )
    .fetch_optional(conn)
    .await?;
    Ok(revoked.map(|row| (row.id, row.user_id)))
}

pub async fn revoke_all(conn: &mut PgConnection, user_id: Uuid) -> Result<(), AppError> {
    sqlx::query!("DELETE FROM user_sessions WHERE user_id = $1", user_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Apaga sessões e links vencidos. Devolve quantas linhas saíram.
pub async fn cleanup(db: &PgPool) -> Result<u64, AppError> {
    let sessions = sqlx::query!(
        "DELETE FROM user_sessions WHERE idle_expires_at <= now() OR absolute_expires_at <= now()"
    )
    .execute(db)
    .await?;
    let tokens = sqlx::query!("DELETE FROM auth_tokens WHERE expires_at <= now()")
        .execute(db)
        .await?;
    Ok(sessions.rows_affected() + tokens.rows_affected())
}

pub fn cookie(token: &Token) -> Result<HeaderValue, AppError> {
    set_cookie(token.expose(), MAX_AGE_SECS)
}

pub fn clear_cookie() -> Result<HeaderValue, AppError> {
    set_cookie("", 0)
}

fn set_cookie(value: &str, max_age: u32) -> Result<HeaderValue, AppError> {
    let mut header = HeaderValue::from_str(&format!(
        "{COOKIE}={value}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age={max_age}"
    ))
    .map_err(|_| AppError::Internal("cookie de sessão inválido"))?;
    header.set_sensitive(true);
    Ok(header)
}

/// Token do cookie de sessão. Um valor fora do formato é ignorado.
pub fn token_from(headers: &HeaderMap) -> Option<Token> {
    token_in(headers, COOKIE)
}

pub(crate) fn token_in(headers: &HeaderMap, cookie: &str) -> Option<Token> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == cookie)
        .and_then(|(_, value)| Token::parse(value))
}
