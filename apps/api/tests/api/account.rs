//! `GET /v1/me`: a pessoa e as empresas de que ela participa.
use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::common::app::TestApp;

async fn me(app: &TestApp, session: &str) -> Value {
    let reply = app.get("/v1/me").session(session).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    reply.body
}

#[tokio::test]
async fn me_lista_so_as_proprias_empresas() {
    let app = TestApp::new().await;
    let (ana, bia) = (app.db.user().await, app.db.user().await);
    let beta = app.db.tenant_named(ana, "beta").await;
    let gama = app.db.tenant_named(bia, "Gama").await;
    let alfa = app.db.tenant_named(ana, "Alfa").await;
    let zeta = app.db.tenant_named(ana, "Zeta").await;
    let otica = app.db.tenant_named(ana, "Ótica").await;
    app.db.tenant_named(bia, "Só da Bia").await;
    app.db.join(&gama, ana, "sales").await;

    let body = me(&app, &app.session_for(ana).await).await;
    assert_eq!(body["id"], ana.to_string());
    assert_eq!(
        body["tenants"],
        json!([
            { "slug": alfa.slug, "name": "Alfa", "role": "owner", "suspended": false },
            { "slug": beta.slug, "name": "beta", "role": "owner", "suspended": false },
            { "slug": gama.slug, "name": "Gama", "role": "sales", "suspended": false },
            { "slug": otica.slug, "name": "Ótica", "role": "owner", "suspended": false },
            { "slug": zeta.slug, "name": "Zeta", "role": "owner", "suspended": false },
        ])
    );
}

#[tokio::test]
async fn me_mostra_a_ultima_empresa_aberta() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let (a, b) = (app.db.tenant(user).await, app.db.tenant(user).await);
    let session = app.session_for(user).await;
    for tenant in [&b, &a, &b] {
        let path = format!("/v1/t/{}", tenant.slug);
        app.get(&path).session(&session).await;
        assert_eq!(
            me(&app, &session).await["last_tenant"],
            tenant.slug.as_str()
        );
    }
}

#[tokio::test]
async fn ultima_empresa_some_quando_o_vinculo_acaba() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let tenant = app.db.tenant(user).await;
    let session = app.session_for(user).await;
    let path = format!("/v1/t/{}", tenant.slug);
    app.get(&path).session(&session).await;

    let mut tx = app.db.as_owner(&tenant).await;
    sqlx::query("DELETE FROM tenant_memberships WHERE user_id = $1")
        .bind(user)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let body = me(&app, &session).await;
    assert_eq!(body["last_tenant"], Value::Null);
    assert_eq!(body["tenants"], json!([]));
}

#[tokio::test]
async fn me_sem_empresas_devolve_lista_vazia() {
    let app = TestApp::new().await;
    let session = app.session_for(app.db.user().await).await;
    let body = me(&app, &session).await;
    assert_eq!(body["tenants"], json!([]));
    assert!(body.as_object().unwrap().contains_key("last_tenant"));
    assert_eq!(body["last_tenant"], Value::Null);
}
