//! Dispositivos conectados e limpeza do que venceu.
use crate::common::{
    app::{COOKIE, PASSWORD, TestApp},
    unique_email,
};
use api::modules::auth::{access::Visitor, session::cleanup};
use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use std::net::SocketAddr;
use uuid::Uuid;

const SESSIONS: &str = "/v1/me/sessions";
const NO_SESSION: (u16, &str) = (401, "unauthenticated");

async fn account(app: &TestApp) -> (Uuid, String) {
    let email = unique_email("ana");
    (app.create_user(&email, PASSWORD).await, email)
}

async fn list(app: &TestApp, session: &str) -> Vec<Value> {
    let reply = app.get(SESSIONS).session(session).await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.body.as_array().unwrap().clone()
}

/// Identificador da sessão deste token.
async fn current_id(app: &TestApp, session: &str) -> String {
    let sessions = list(app, session).await;
    let current: Vec<&Value> = sessions.iter().filter(|s| s["current"] == true).collect();
    assert_eq!(current.len(), 1);
    current[0]["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn lista_so_as_proprias_sessoes_validas() {
    let app = TestApp::new().await;
    let (_, ana) = account(&app).await;
    let (_, bia) = account(&app).await;
    let phone = app.login(&ana, PASSWORD).await;
    let expired = app.login(&ana, PASSWORD).await;
    let laptop = app.login(&ana, PASSWORD).await;
    app.login(&bia, PASSWORD).await;
    let expired_id: Uuid = current_id(&app, &expired).await.parse().unwrap();
    sqlx::query("UPDATE user_sessions SET idle_expires_at = now() WHERE id = $1")
        .bind(expired_id)
        .execute(&app.db.owner)
        .await
        .unwrap();

    let sessions = list(&app, &phone).await;
    let ids: Vec<&str> = sessions.iter().map(|s| s["id"].as_str().unwrap()).collect();
    assert_eq!(
        ids,
        [
            current_id(&app, &phone).await,
            current_id(&app, &laptop).await
        ]
    );
    assert_eq!(sessions[0]["ip"], "203.0.113.10");
    assert_eq!(sessions[0]["user_agent"], "Navegador de teste");
    let mut keys: Vec<&String> = sessions[0].as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "created_at",
            "current",
            "id",
            "ip",
            "last_seen_at",
            "user_agent"
        ]
    );
}

#[tokio::test]
async fn encerrar_sessao_de_outra_pessoa_da_404() {
    let app = TestApp::new().await;
    let (_, ana) = account(&app).await;
    let (_, bia) = account(&app).await;
    let ana = app.login(&ana, PASSWORD).await;
    let bia = app.login(&bia, PASSWORD).await;
    let target = current_id(&app, &bia).await;
    for id in [target.as_str(), &Uuid::now_v7().to_string(), "nao-e-uuid"] {
        let path = format!("{SESSIONS}/{id}");
        let reply = app.call(Method::DELETE, &path, None).session(&ana).await;
        assert_eq!(reply.problem(), (404, "not-found"), "{id}");
    }
    let still_valid = app.get("/v1/me").session(&bia).await;
    assert_eq!(still_valid.status, StatusCode::OK);
}

#[tokio::test]
async fn encerrar_uma_e_encerrar_as_outras() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let mut sessions = Vec::new();
    for _ in 0..4 {
        sessions.push(app.login(&email, PASSWORD).await);
    }
    let [current, single, others @ ..] = sessions.as_slice() else {
        unreachable!()
    };

    let path = format!("{SESSIONS}/{}", current_id(&app, single).await);
    let reply = app.call(Method::DELETE, &path, None).session(current).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let me = app.get("/v1/me").session(single).await;
    assert_eq!(me.problem(), NO_SESSION);
    assert_eq!(list(&app, current).await.len(), 3);

    let reply = app
        .call(Method::DELETE, SESSIONS, None)
        .session(current)
        .await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    for session in others {
        let me = app.get("/v1/me").session(session).await;
        assert_eq!(me.problem(), NO_SESSION);
    }
    assert_eq!(list(&app, current).await.len(), 1);

    let revocations = app.audit_actions(user).await;
    assert_eq!(
        revocations
            .iter()
            .filter(|action| *action == "auth.session_revoked")
            .count(),
        2
    );
}

#[tokio::test]
async fn limpeza_apaga_so_o_que_venceu() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let valid = app.login(&email, PASSWORD).await;
    let expired = app.login(&email, PASSWORD).await;
    let expired: Uuid = current_id(&app, &expired).await.parse().unwrap();
    sqlx::query("UPDATE user_sessions SET absolute_expires_at = now() WHERE id = $1")
        .bind(expired)
        .execute(&app.db.owner)
        .await
        .unwrap();

    let (old_link, valid_link) = (unique_email("vencido"), unique_email("valido"));
    for email in [&old_link, &valid_link] {
        app.post("/v1/auth/signup", json!({ "email": email })).await;
        app.last_link(email).await;
    }
    sqlx::query("UPDATE auth_tokens SET expires_at = now() WHERE email = $1::citext")
        .bind(&old_link)
        .execute(&app.db.owner)
        .await
        .unwrap();

    assert!(cleanup(&app.db.app).await.unwrap() >= 2);
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM user_sessions WHERE user_id = $1")
        .bind(user)
        .fetch_one(&app.db.owner)
        .await
        .unwrap();
    assert_eq!(sessions, 1);
    assert_eq!(list(&app, &valid).await.len(), 1);
    let links: Vec<String> =
        sqlx::query_scalar("SELECT email::text FROM auth_tokens WHERE email::text = ANY($1)")
            .bind([old_link, valid_link.clone()])
            .fetch_all(&app.db.owner)
            .await
            .unwrap();
    assert_eq!(links, [valid_link]);
}

/// Quem as páginas públicas de proposta enxergam com este cookie.
async fn visitor(app: &TestApp, cookie: &str) -> Option<Uuid> {
    let (mut parts, ()) = Request::builder()
        .header(header::COOKIE, cookie)
        .extension(ConnectInfo(SocketAddr::from(([203, 0, 113, 10], 50_000))))
        .body(())
        .unwrap()
        .into_parts();
    let visitor = Visitor::from_request_parts(&mut parts, &app.state).await;
    visitor.unwrap_or_else(|error| panic!("{error}")).user_id
}

#[tokio::test]
async fn visitante_com_cookie_estranho() {
    let app = TestApp::new().await;
    let ana = app.db.user().await;
    let valid = app.session_for(ana).await;
    let expired = app.session_for(ana).await;
    let id: Uuid = current_id(&app, &expired).await.parse().unwrap();
    sqlx::query("UPDATE user_sessions SET idle_expires_at = now() WHERE id = $1")
        .bind(id)
        .execute(&app.db.owner)
        .await
        .unwrap();
    assert_eq!(visitor(&app, &format!("{COOKIE}={valid}")).await, Some(ana));
    for strange in [
        format!("{COOKIE}={expired}"),
        format!("{COOKIE}={}", "a".repeat(64)),
        format!("{COOKIE}=abc"),
        format!("{COOKIE}="),
        "outro=1".to_owned(),
    ] {
        assert_eq!(visitor(&app, &strange).await, None, "{strange}");
    }
}
