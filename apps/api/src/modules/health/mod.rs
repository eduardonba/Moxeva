//! Verificações de saúde para orquestração (Docker healthcheck, balanceadores).

use std::time::Duration;

use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    app::AppState,
    shared::error::{AppError, Problem},
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(live))
        .routes(routes!(ready))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthStatus {
    /// Sempre `ok` quando a resposta é 200.
    pub status: &'static str,
}

/// O processo está de pé.
#[utoipa::path(
    get,
    path = "/health/live",
    tag = "health",
    responses((status = 200, description = "Processo ativo", body = HealthStatus))
)]
pub async fn live() -> Json<HealthStatus> {
    Json(HealthStatus { status: "ok" })
}

/// A API consegue atender: o banco responde.
#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    responses(
        (status = 200, description = "Pronta para receber tráfego", body = HealthStatus),
        (status = 503, description = "Dependência indisponível", body = Problem, content_type = "application/problem+json")
    )
)]
pub async fn ready(State(state): State<AppState>) -> Result<Json<HealthStatus>, AppError> {
    let check = sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&state.db);
    match tokio::time::timeout(Duration::from_secs(2), check).await {
        Ok(Ok(_)) => Ok(Json(HealthStatus { status: "ok" })),
        Ok(Err(error)) => {
            tracing::warn!(error = %error, "banco de dados indisponível");
            Err(AppError::ServiceUnavailable)
        }
        Err(_) => {
            tracing::warn!("verificação do banco excedeu o tempo limite");
            Err(AppError::ServiceUnavailable)
        }
    }
}
