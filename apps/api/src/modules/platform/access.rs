//! Quem entra na administração do Moxeva. Toda rota de `/v1/admin` recebe um destes extratores.
//!
//! Quem não administra recebe sempre `NotFound`, o mesmo de um endereço que não existe, qualquer que
//! seja o motivo. O motivo vai só para o log.

use axum::{extract::FromRequestParts, http::request::Parts};
use sqlx::PgPool;

use super::session;
use crate::{
    app::AppState,
    modules::{auth::access::CurrentSession, users::Me},
    shared::{error::AppError, request::RequestContext},
};

/// Quem administra, tenha ou não digitado a senha de novo. Só para as rotas da própria sessão.
pub struct Administrator {
    pub session: CurrentSession,
    /// Conexão com a role `app_admin`. É a única que este módulo usa para as empresas.
    pub db: PgPool,
}

impl FromRequestParts<AppState> for Administrator {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(db) = state.admin.clone() else {
            return Err(AppError::NotFound);
        };
        // Até o limite de chamadas vira 404: um 429 aqui diria que há algo neste endereço.
        let session = CurrentSession::from_request_parts(parts, state)
            .await
            .map_err(hide)?;
        let administers = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM platform_admins WHERE user_id = $1) AS "found!""#,
            session.user.id,
        )
        .fetch_one(&db)
        .await
        .map_err(|error| hide(error.into()))?;
        if !administers {
            tracing::warn!(user_id = %session.user.id, "administração recusada");
            return Err(AppError::NotFound);
        }
        Ok(Self { session, db })
    }
}

/// O erro de quem ainda não provou que administra.
fn hide(error: AppError) -> AppError {
    if !matches!(error, AppError::Unauthenticated) {
        tracing::error!(%error, "administração sem resposta: não deu para saber quem pediu");
    }
    AppError::NotFound
}

/// Quem administra e digitou a senha há pouco. Vale para todas as outras rotas.
pub struct PlatformAdmin {
    pub user: Me,
    pub context: RequestContext,
    pub db: PgPool,
}

impl FromRequestParts<AppState> for PlatformAdmin {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Administrator { session, db } = Administrator::from_request_parts(parts, state).await?;
        if !session::is_open(&db, &session, &parts.headers).await? {
            return Err(AppError::AdminSessionRequired);
        }
        Ok(Self {
            user: session.user,
            context: session.context,
            db,
        })
    }
}
