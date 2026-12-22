//! Inventário de acesso: nenhuma rota nova nasce sem declarar quem pode chamá-la, e a declaração
//! é conferida contra o comportamento real.
use crate::common::app::TestApp;
use axum::http::Method;
use serde_json::Value;

/// Método, caminho e o que a rota declara em `x-access`.
fn declared_routes() -> Vec<(Method, String, Option<String>)> {
    let spec: Value = serde_json::to_value(api::openapi::spec()).unwrap();
    let mut routes = Vec::new();
    for (path, operations) in spec["paths"].as_object().unwrap() {
        for (method, operation) in operations.as_object().unwrap() {
            routes.push((
                method.to_uppercase().parse().unwrap(),
                path.clone(),
                operation["x-access"].as_str().map(ToOwned::to_owned),
            ));
        }
    }
    routes
}

#[test]
fn toda_rota_v1_declara_o_acesso() {
    let v1: Vec<_> = declared_routes()
        .into_iter()
        .filter(|(_, path, _)| path.starts_with("/v1/"))
        .collect();
    assert!(v1.len() >= 14, "{}", v1.len());
    for (method, path, access) in v1 {
        assert!(
            matches!(access.as_deref(), Some("public" | "session")),
            "{method} {path}: declare x-access"
        );
    }
}

#[tokio::test]
async fn rota_com_sessao_recusa_quem_nao_entrou() {
    let app = TestApp::new().await;
    let mut checked = 0;
    for (method, path, access) in declared_routes() {
        if access.as_deref() != Some("session") {
            continue;
        }
        let concrete = path.replace("{id}", "0190a5b0-0000-7000-8000-000000000000");
        let reply = app.call(method.clone(), &concrete, None).await;
        assert_eq!(reply.problem(), (401, "unauthenticated"), "{method} {path}");
        checked += 1;
    }
    assert!(checked >= 6, "{checked}");
}
