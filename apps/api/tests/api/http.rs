//! Testes HTTP que não dependem de banco: o pool aponta para um endereço inacessível.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use api::{
    AppState, RouterOptions,
    app::Settings,
    build_router,
    modules::auth::password::Passwords,
    shared::{
        background::Background, mail::Mailer, pdf::PdfQueue, rate_limit::RateLimiter,
        secret::Secret,
    },
};
use axum::{
    Router,
    body::Body,
    extract::connect_info::MockConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

fn app() -> Router {
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(300))
        .connect_lazy("postgres://ninguem:nada@127.0.0.1:1/inexistente")
        .unwrap_or_else(|error| panic!("URL de teste inválida: {error}"));
    build_router(
        AppState {
            db: pool,
            admin: None,
            passwords: Passwords::new(1, Duration::from_secs(5))
                .unwrap_or_else(|error| panic!("{error}")),
            limiter: Arc::new(RateLimiter::new(100)),
            mailer: Mailer::memory(),
            background: Background::new(1),
            pdf: PdfQueue::new(1, Duration::from_secs(1)),
            settings: Arc::new(Settings {
                app_origin: APP_ORIGIN.into(),
                audit_ip_key: Secret::new("chave de teste"),
                share_link_key: Secret::new("chave dos links nos testes, com 32"),
            }),
        },
        &RouterOptions {
            expose_docs: false,
            request_timeout: Duration::from_secs(5),
        },
    )
    .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 50_000))))
}

const APP_ORIGIN: &str = "https://app.teste.example";

async fn send(request: Request<Body>) -> (StatusCode, axum::http::HeaderMap, serde_json::Value) {
    let response = app()
        .oneshot(request)
        .await
        .unwrap_or_else(|error| panic!("falha na requisição: {error}"));
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .unwrap_or_else(|error| panic!("falha ao ler o corpo: {error}"))
        .to_bytes();
    let json = if bytes.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null)
    };
    (status, headers, json)
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri)
        .body(Body::empty())
        .unwrap_or_else(|error| panic!("requisição inválida: {error}"))
}

#[tokio::test]
async fn live_responde_ok() {
    let (status, _, body) = send(get("/health/live")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, serde_json::json!({ "status": "ok" }));
}

#[tokio::test]
async fn ready_retorna_503_quando_o_banco_esta_fora() {
    let (status, headers, body) = send(get("/health/ready")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    assert_eq!(body["type"], "service-unavailable");
    assert_eq!(body["status"], 503);
}

#[tokio::test]
async fn rota_inexistente_retorna_problem_json_sem_detalhes_internos() {
    let (status, headers, body) = send(get("/v1/nao-existe")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    assert_eq!(
        body,
        serde_json::json!({ "type": "not-found", "title": "Recurso não encontrado", "status": 404 })
    );
}

#[tokio::test]
async fn respostas_tem_headers_de_seguranca_e_request_id() {
    let (_, headers, _) = send(get("/health/live")).await;
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(headers[header::X_FRAME_OPTIONS], "DENY");
    assert_eq!(headers[header::REFERRER_POLICY], "no-referrer");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(
        headers[header::CONTENT_SECURITY_POLICY],
        "default-src 'none'; frame-ancestors 'none'"
    );
    assert!(headers.contains_key("x-request-id"));
}

#[tokio::test]
async fn corpo_acima_do_limite_e_rejeitado() {
    let oversized = vec![b'a'; api::shared::middleware::MAX_BODY_BYTES + 1];
    let request = Request::post("/health/live")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, oversized.len())
        .body(Body::from(oversized))
        .unwrap_or_else(|error| panic!("requisição inválida: {error}"));
    let (status, _, _) = send(request).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn documentacao_nao_e_exposta_fora_de_desenvolvimento() {
    let (status, _, _) = send(get("/docs")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = send(get("/openapi.json")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[test]
fn especificacao_openapi_lista_as_rotas_de_saude() {
    let spec = api::openapi::spec();
    let paths: Vec<&String> = spec.paths.paths.keys().collect();
    assert!(paths.iter().any(|path| *path == "/health/live"));
    assert!(paths.iter().any(|path| *path == "/health/ready"));
}

#[tokio::test]
async fn escrita_sem_origin_e_recusada() {
    let post = |origin: Option<&str>| {
        let mut request = Request::post("/v1/nao-existe");
        if let Some(origin) = origin {
            request = request.header(header::ORIGIN, origin);
        }
        request
            .body(Body::empty())
            .unwrap_or_else(|error| panic!("requisição inválida: {error}"))
    };
    for origin in [None, Some("null"), Some("https://outro.example")] {
        let (status, _, body) = send(post(origin)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{origin:?}");
        assert_eq!(body["type"], "origin-mismatch");
    }
    let (status, _, _) = send(post(Some(APP_ORIGIN))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = send(get("/health/live")).await;
    assert_eq!(status, StatusCode::OK);
}
