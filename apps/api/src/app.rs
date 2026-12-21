use std::time::Duration;

use axum::Router;
use sqlx::PgPool;
use utoipa_scalar::{Scalar, Servable};

use crate::{
    openapi,
    shared::{error, middleware},
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

pub struct RouterOptions {
    /// Expõe `/docs` (Scalar) e `/openapi.json`. Somente em desenvolvimento.
    pub expose_docs: bool,
    pub request_timeout: Duration,
}

pub fn build_router(state: AppState, options: &RouterOptions) -> Router {
    let (router, spec) = openapi::api_router().split_for_parts();
    let mut router = router.with_state(state).fallback(error::not_found);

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
