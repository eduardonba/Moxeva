//! Quem pode chamar cada rota. Todo handler de `/v1` recebe um destes extratores. A exceção é o
//! logout, que confere o limite só depois de encerrar a sessão (`service::logout`).

use axum::{extract::FromRequestParts, http::request::Parts};
use uuid::Uuid;

use super::session;
use crate::{
    app::AppState,
    modules::users::Me,
    shared::{
        error::AppError,
        rate_limit::{PUBLIC_IP, USER},
        request::RequestContext,
    },
};

/// Rota aberta, com limite de chamadas por endereço.
pub struct PublicRequest(pub RequestContext);

impl FromRequestParts<AppState> for PublicRequest {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let context = RequestContext::from_request_parts(parts, state).await?;
        state.limiter.hit(&PUBLIC_IP, &context.rate_key(), "")?;
        Ok(Self(context))
    }
}

/// Quem abre uma página pública que alguém da empresa também pode abrir. Um cookie que não vale é
/// o mesmo que nenhum: o cliente pode ter um antigo, e não pode ser barrado por isso.
pub struct Visitor {
    pub context: RequestContext,
    pub user_id: Option<Uuid>,
}

impl FromRequestParts<AppState> for Visitor {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let PublicRequest(context) = PublicRequest::from_request_parts(parts, state).await?;
        let user_id = match session::token_from(&parts.headers) {
            Some(token) => {
                let token_hash = token.hash();
                sqlx::query_scalar!(
                    "SELECT user_id FROM user_sessions
                     WHERE token_hash = $1
                       AND idle_expires_at > now() AND absolute_expires_at > now()",
                    token_hash.as_slice(),
                )
                .fetch_optional(&state.db)
                .await?
            }
            None => None,
        };
        Ok(Self { context, user_id })
    }
}

/// Rota que exige sessão válida, com limite de chamadas por pessoa.
pub struct CurrentSession {
    pub session_id: Uuid,
    pub user: Me,
    pub context: RequestContext,
}

impl FromRequestParts<AppState> for CurrentSession {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let context = RequestContext::from_request_parts(parts, state).await?;
        let token = session::token_from(&parts.headers).ok_or(AppError::Unauthenticated)?;
        let token_hash = token.hash();
        let found = sqlx::query!(
            r#"SELECT s.id AS session_id, u.id AS user_id, u.name, u.email::text AS "email!",
                      s.last_seen_at < now() - interval '5 minutes' AS "stale!"
               FROM user_sessions s JOIN users u ON u.id = s.user_id
               WHERE s.token_hash = $1
                 AND s.idle_expires_at > now() AND s.absolute_expires_at > now()"#,
            token_hash.as_slice(),
        )
        .fetch_optional(&state.db)
        .await?;
        let Some(row) = found else {
            // Testar cookies inventados gasta o mesmo limite das rotas abertas.
            state.limiter.hit(&PUBLIC_IP, &context.rate_key(), "")?;
            return Err(AppError::Unauthenticated);
        };
        state.limiter.hit(&USER, &row.user_id.to_string(), "")?;
        if row.stale {
            session::renew(&state.db, row.session_id).await?;
        }
        Ok(Self {
            session_id: row.session_id,
            user: Me {
                id: row.user_id,
                name: row.name,
                email: row.email,
            },
            context,
        })
    }
}
