//! Proteção contra CSRF: escritas só são aceitas vindas do próprio app.
//!
//! O servidor web já confere o `Origin`; a API confere de novo, para não depender dele.

use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{Method, header},
    middleware::Next,
    response::Response,
};

use super::error::AppError;

pub async fn require_app_origin(
    State(app_origin): State<Arc<str>>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    if matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    ) {
        return Ok(next.run(request).await);
    }
    let received = request.headers().get(header::ORIGIN);
    if received.is_some_and(|origin| origin.as_bytes() == app_origin.as_bytes()) {
        return Ok(next.run(request).await);
    }
    tracing::warn!(
        ?received,
        expected = %app_origin,
        "escrita recusada: Origin diferente de PUBLIC_APP_ORIGIN"
    );
    Err(AppError::OriginMismatch)
}
