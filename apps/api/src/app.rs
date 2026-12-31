use std::{sync::Arc, time::Duration};

use axum::{Router, middleware::from_fn_with_state};
use sqlx::PgPool;
use utoipa_scalar::{Scalar, Servable};

use crate::{
    modules::auth::password::Passwords,
    openapi,
    shared::{
        background::Background, error, mail::Mailer, middleware, origin::require_app_origin,
        pdf::PdfQueue, rate_limit::RateLimiter, secret::Secret,
    },
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    /// Conexão da administração do Moxeva (`app_admin`). Vazia, `/v1/admin` não existe.
    pub admin: Option<PgPool>,
    pub passwords: Passwords,
    pub limiter: Arc<RateLimiter>,
    pub mailer: Mailer,
    pub background: Background,
    pub pdf: PdfQueue,
    pub settings: Arc<Settings>,
}

/// Configuração que os módulos consultam durante uma requisição.
#[derive(Debug)]
pub struct Settings {
    /// Endereço público do app: origem aceita nas escritas e base dos links enviados por e-mail.
    pub app_origin: Arc<str>,
    pub audit_ip_key: Secret,
    /// Refaz o link de uma proposta. O banco guarda só o hash dele.
    pub share_link_key: Secret,
}

pub struct RouterOptions {
    /// Expõe `/docs` (Scalar) e `/openapi.json`. Somente em desenvolvimento.
    pub expose_docs: bool,
    pub request_timeout: Duration,
}

pub fn build_router(state: AppState, options: &RouterOptions) -> Router {
    let app_origin = Arc::clone(&state.settings.app_origin);
    let (router, spec) = openapi::api_router().split_for_parts();
    let mut router = router
        .with_state(state)
        .fallback(error::not_found)
        .layer(from_fn_with_state(app_origin, require_app_origin));

    if options.expose_docs {
        let json = axum::Json(spec.clone());
        router = router.merge(Scalar::with_url("/docs", spec)).route(
            "/openapi.json",
            axum::routing::get(move || async move { json }),
        );
    }

    middleware::apply(
        router,
        &middleware::SecurityOptions {
            request_timeout: options.request_timeout,
            strict_csp: !options.expose_docs,
        },
    )
}
