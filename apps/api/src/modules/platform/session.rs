//! Sessão da administração: aberta com a senha, vence com 30 minutos sem uso ou 8 horas no total.
//! Só vale junto com a sessão comum que a abriu, e some com ela ou com o acesso, no banco.

use axum::http::{HeaderMap, HeaderValue};
use sqlx::PgPool;
use uuid::Uuid;

use super::access::Administrator;
use crate::{
    app::AppState,
    modules::auth::{access::CurrentSession, password::Verdict, service, session::token_in},
    shared::{
        audit::{self, PlatformAction, PlatformEvent},
        error::AppError,
        rate_limit::{Hit, PLATFORM_PASSWORD},
        secret::Secret,
        token::Token,
    },
};

const COOKIE: &str = "__Host-admin";
const MAX_AGE_SECS: u32 = 8 * 60 * 60;

/// Se o cookie abre a administração para esta sessão comum. Registra o uso, no máximo uma vez por
/// minuto.
pub async fn is_open(
    db: &PgPool,
    session: &CurrentSession,
    headers: &HeaderMap,
) -> Result<bool, AppError> {
    let Some(token) = token_in(headers, COOKIE) else {
        return Ok(false);
    };
    let token_hash = token.hash();
    let stale = sqlx::query_scalar!(
        r#"SELECT last_seen_at < now() - interval '1 minute' AS "stale!"
           FROM platform_sessions
           WHERE token_hash = $1 AND session_id = $2 AND user_id = $3
             AND expires_at > now() AND last_seen_at > now() - interval '30 minutes'"#,
        token_hash.as_slice(),
        session.session_id,
        session.user.id,
    )
    .fetch_optional(db)
    .await?;
    if stale == Some(true) {
        sqlx::query!(
            "UPDATE platform_sessions SET last_seen_at = now() WHERE token_hash = $1",
            token_hash.as_slice(),
        )
        .execute(db)
        .await?;
    }
    Ok(stale.is_some())
}

/// Confere a senha e abre a sessão, no lugar da que houver. Sem registro, ela não nasce.
pub async fn open(
    state: &AppState,
    who: &Administrator,
    password: Secret,
) -> Result<Token, AppError> {
    let CurrentSession {
        session_id,
        user,
        context,
    } = &who.session;
    let subject = user.id.to_string();
    let hits: [Hit<'_>; 1] = [(&PLATFORM_PASSWORD, &subject, "")];
    // Conta antes de conferir, como no login, e devolve se não foi um erro de senha.
    state.limiter.hit_all(&hits)?;
    let outcome = service::verify_password(state, context, &user.email, password).await;
    if !matches!(outcome, Ok((_, Verdict::Mismatch))) {
        state.limiter.refund(&hits);
    }
    let event = |action| PlatformEvent {
        action,
        actor: Some(user.id),
        entity: Some(("user", user.id)),
        changes: None,
    };
    let request = Some((&*state.settings, context));
    let mut tx = who.db.begin().await?;
    let (Some(_), Verdict::Match { .. }) = outcome? else {
        audit::record_platform(&mut tx, request, event(PlatformAction::LoginFailed)).await?;
        tx.commit().await?;
        return Err(AppError::InvalidCredentials);
    };
    let token = Token::generate()?;
    let token_hash = token.hash();
    let opened = sqlx::query!(
        "INSERT INTO platform_sessions (token_hash, user_id, session_id) VALUES ($1, $2, $3)
         ON CONFLICT (session_id) DO UPDATE
         SET token_hash = excluded.token_hash, created_at = now(), last_seen_at = now(),
             expires_at = now() + interval '8 hours'",
        token_hash.as_slice(),
        user.id,
        session_id,
    )
    .execute(&mut *tx)
    .await
    .map_err(AppError::from);
    if let Err(error) = opened {
        // Perdeu o acesso ou a sessão comum enquanto a senha era conferida.
        let gone = ["user_id", "session_id"]
            .iter()
            .any(|column| error.violates(&format!("platform_sessions_{column}_fkey")));
        return Err(if gone { AppError::NotFound } else { error });
    }
    audit::record_platform(&mut tx, request, event(PlatformAction::Login)).await?;
    tx.commit().await?;
    Ok(token)
}

/// Sai da administração, sem sair da conta.
pub async fn close(db: &PgPool, session_id: Uuid) -> Result<(), AppError> {
    sqlx::query!(
        "DELETE FROM platform_sessions WHERE session_id = $1",
        session_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub fn cookie(token: &Token) -> Result<HeaderValue, AppError> {
    set_cookie(token.expose(), MAX_AGE_SECS)
}

pub fn clear_cookie() -> Result<HeaderValue, AppError> {
    set_cookie("", 0)
}

/// `Strict`: nenhum link de fora abre a administração já dentro dela.
fn set_cookie(value: &str, max_age: u32) -> Result<HeaderValue, AppError> {
    let mut header = HeaderValue::from_str(&format!(
        "{COOKIE}={value}; Path=/; HttpOnly; Secure; SameSite=Strict; Max-Age={max_age}"
    ))
    .map_err(|_| AppError::Internal("cookie da administração inválido"))?;
    header.set_sensitive(true);
    Ok(header)
}
