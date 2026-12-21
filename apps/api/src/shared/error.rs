//! Erros da aplicação, convertidos em respostas RFC 9457 (`application/problem+json`).
//!
//! Detalhes internos (mensagens do banco, causas) vão apenas para o log, nunca para o cliente.

use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("recurso não encontrado")]
    NotFound,
    #[error("serviço temporariamente indisponível")]
    ServiceUnavailable,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// Corpo de erro padronizado (RFC 9457).
#[derive(Debug, Serialize, ToSchema)]
pub struct Problem {
    /// Identificador do tipo de erro.
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// Resumo legível, estável para o mesmo tipo.
    pub title: &'static str,
    /// Código HTTP.
    pub status: u16,
}

impl AppError {
    fn parts(&self) -> (StatusCode, &'static str, &'static str) {
        match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not-found", "Recurso não encontrado"),
            Self::ServiceUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "service-unavailable",
                "Serviço temporariamente indisponível",
            ),
            Self::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal-error",
                "Erro interno",
            ),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let Self::Database(error) = &self {
            tracing::error!(error = %error, "erro de banco de dados");
        }
        let (status, kind, title) = self.parts();
        let body = Problem {
            kind,
            title,
            status: status.as_u16(),
        };
        let mut response = (status, axum::Json(body)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        response
    }
}

/// Resposta para rotas inexistentes.
pub async fn not_found() -> AppError {
    AppError::NotFound
}
