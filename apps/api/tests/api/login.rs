//! Entrar, sair e a sessão atual.
use std::{net::TcpListener, time::Duration};

use crate::common::{
    app::{Call, PASSWORD, Reply, TestApp},
    unique_email, unique_ip, without_tenants,
};
use api::modules::auth::password::Passwords;
use argon2::{Algorithm, Argon2, Params, Version, password_hash::PasswordHasher};
use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const LOGIN: &str = "/v1/auth/login";
const WRONG: (u16, &str) = (401, "invalid-credentials");
const NO_SESSION: (u16, &str) = (401, "unauthenticated");
const LIMITED: (u16, &str) = (429, "rate-limited");

fn login(app: &TestApp, email: &str, password: &str) -> Call {
    app.post(LOGIN, json!({ "email": email, "password": password }))
}

async fn me(app: &TestApp, session: &str) -> Reply {
    app.get("/v1/me").session(session).await
}

async fn account(app: &TestApp) -> (Uuid, String) {
    let email = unique_email("ana");
    (app.create_user(&email, PASSWORD).await, email)
}

/// Muda as datas da única sessão da pessoa, como se o tempo tivesse passado.
async fn set_session(app: &TestApp, user: Uuid, update: &'static str) {
    sqlx::query(update)
        .bind(user)
        .execute(&app.db.owner)
        .await
        .unwrap();
}

#[tokio::test]
async fn login_devolve_me_e_cookie_novo() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let first = login(&app, &email, PASSWORD).await;
    let second = login(&app, &format!(" {} ", email.to_uppercase()), PASSWORD).await;
    let expected = json!({ "id": user, "name": "Ana", "email": email });
    assert_eq!((first.status, &first.body), (StatusCode::OK, &expected));
    assert_eq!((second.status, &second.body), (StatusCode::OK, &expected));
    assert_ne!(first.session(), second.session());
    let account = me(&app, &first.session()).await.body;
    assert_eq!(account, without_tenants(&expected));
}

#[tokio::test]
async fn senha_com_espacos_e_emoji_entra() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    app.create_user(&email, "  senha 🔑 çá  ").await;
    let exact = login(&app, &email, "  senha 🔑 çá  ").await;
    assert_eq!(exact.status, StatusCode::OK);
    assert_eq!(login(&app, &email, "senha 🔑 çá").await.problem(), WRONG);
}

#[tokio::test]
async fn senha_errada_e_email_inexistente_sao_iguais() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let wrong = login(&app, &email, "senha errada mesmo").await;
    let unknown = login(&app, &unique_email("ninguem"), PASSWORD).await;
    assert_eq!(wrong.problem(), WRONG);
    assert_eq!(wrong.fingerprint(), unknown.fingerprint());
}

/// O hash é calculado mesmo sem conta. Sem isso a resposta rápida contaria quem tem cadastro.
#[tokio::test]
async fn sem_vaga_para_o_hash_da_503_com_e_sem_conta() {
    let (_, email) = account(&TestApp::new().await).await;
    let app = TestApp::with(|state| {
        state.passwords = Passwords::new(0, Duration::from_millis(10)).unwrap();
    })
    .await;
    let known = login(&app, &email, PASSWORD).await;
    let unknown = login(&app, &unique_email("ninguem"), PASSWORD).await;
    assert_eq!(known.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(known.fingerprint(), unknown.fingerprint());
}

/// Sobrecarga é passageira: a tela pede para tentar de novo, em vez de falar em erro interno.
#[tokio::test]
async fn sem_conexao_livre_com_o_banco_da_503() {
    // Aceita a conexão e nunca responde, como um banco que não dá conta.
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = PgConnectOptions::new()
        .host("127.0.0.1")
        .port(silent.local_addr().unwrap().port());
    let app = TestApp::with(|state| {
        state.db = PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(100))
            .connect_lazy_with(address);
    })
    .await;
    let reply = login(&app, &unique_email("ana"), PASSWORD).await;
    assert_eq!(reply.problem(), (503, "busy"));
}

#[tokio::test]
async fn cookie_enviado_antes_do_login_nao_vira_sessao() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let chosen = "a".repeat(64);
    let reply = login(&app, &email, PASSWORD).session(&chosen).await;
    assert_ne!(reply.session(), chosen);
    assert_eq!(me(&app, &chosen).await.problem(), NO_SESSION);
}

#[tokio::test]
async fn sem_sessao_ou_com_cookie_invalido_da_401() {
    let app = TestApp::new().await;
    assert_eq!(app.get("/v1/me").await.problem(), NO_SESSION);
    for cookie in ["", "curto", &"A".repeat(64), &"b".repeat(64)] {
        assert_eq!(me(&app, cookie).await.problem(), NO_SESSION, "{cookie}");
    }
}

#[tokio::test]
async fn sessao_vence_por_inatividade_e_por_idade() {
    let app = TestApp::new().await;
    for expired in [
        "UPDATE user_sessions SET idle_expires_at = now() WHERE user_id = $1",
        "UPDATE user_sessions SET absolute_expires_at = now() WHERE user_id = $1",
    ] {
        let (user, email) = account(&app).await;
        let session = app.login(&email, PASSWORD).await;
        assert_eq!(me(&app, &session).await.status, StatusCode::OK);
        set_session(&app, user, expired).await;
        assert_eq!(me(&app, &session).await.problem(), NO_SESSION, "{expired}");
    }
}

#[tokio::test]
async fn uso_renova_a_inatividade_no_maximo_a_cada_5_min() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let session = app.login(&email, PASSWORD).await;
    for (used, expected) in [
        (
            "UPDATE user_sessions SET last_seen_at = now() - interval '1 minute',
                    idle_expires_at = now() + interval '1 day' WHERE user_id = $1",
            "SELECT last_seen_at < now() - interval '50 seconds'
                    AND idle_expires_at < now() + interval '2 days'
             FROM user_sessions WHERE user_id = $1",
        ),
        (
            "UPDATE user_sessions SET last_seen_at = now() - interval '6 minutes',
                    idle_expires_at = now() + interval '1 day' WHERE user_id = $1",
            "SELECT last_seen_at > now() - interval '1 minute'
                    AND idle_expires_at > now() + interval '6 days'
             FROM user_sessions WHERE user_id = $1",
        ),
        (
            "UPDATE user_sessions SET last_seen_at = now() - interval '6 minutes',
                    absolute_expires_at = now() + interval '1 hour' WHERE user_id = $1",
            "SELECT idle_expires_at = absolute_expires_at FROM user_sessions WHERE user_id = $1",
        ),
    ] {
        set_session(&app, user, used).await;
        assert_eq!(me(&app, &session).await.status, StatusCode::OK);
        let holds: bool = sqlx::query_scalar(expected)
            .bind(user)
            .fetch_one(&app.db.owner)
            .await
            .unwrap();
        assert!(holds, "{expected}");
    }
}

#[tokio::test]
async fn sair_apaga_a_sessao_e_o_cookie() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let session = app.login(&email, PASSWORD).await;
    for _ in 0..2 {
        let reply = app
            .call(Method::POST, "/v1/auth/logout", None)
            .session(&session)
            .await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
        assert_eq!(
            reply.set_cookie().unwrap(),
            "__Host-sid=; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=0"
        );
        assert_eq!(me(&app, &session).await.problem(), NO_SESSION);
    }
    let without_session = app.call(Method::POST, "/v1/auth/logout", None).await;
    assert_eq!(without_session.status, StatusCode::NO_CONTENT);
}

/// Quem divide o endereço com muita gente também precisa conseguir sair.
#[tokio::test]
async fn sair_funciona_com_o_limite_do_endereco_esgotado() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let session = app.login(&email, PASSWORD).await;
    let logout = || app.call(Method::POST, "/v1/auth/logout", None);
    while logout().await.status != StatusCode::TOO_MANY_REQUESTS {}
    let reply = logout().session(&session).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let elsewhere = app.get("/v1/me").session(&session).with_ip("198.51.100.1");
    assert_eq!(elsewhere.await.problem(), NO_SESSION);
}

#[tokio::test]
async fn decimo_primeiro_erro_da_429_e_outro_ip_entra() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    for _ in 0..10 {
        assert_eq!(login(&app, &email, "senha errada").await.problem(), WRONG);
    }
    assert_eq!(login(&app, &email, PASSWORD).await.problem(), LIMITED);
    let elsewhere = login(&app, &email, PASSWORD).with_ip("198.51.100.1").await;
    assert_eq!(elsewhere.status, StatusCode::OK);
}

#[tokio::test]
async fn acertos_nao_gastam_o_limite() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    for _ in 0..15 {
        app.login(&email, PASSWORD).await;
    }
}

#[tokio::test]
async fn limite_por_conta_tem_teto_alto() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    for host in 0..100 {
        let ip = format!("198.51.100.{host}");
        let reply = login(&app, &email, "senha errada").with_ip(&ip).await;
        assert_eq!(reply.problem(), WRONG, "{ip}");
    }
    let reply = login(&app, &email, PASSWORD)
        .with_ip("198.51.100.200")
        .await;
    assert_eq!(reply.problem(), LIMITED);
}

#[tokio::test]
async fn login_atualiza_hash_antigo() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let old = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(19 * 1024, 1, 1, None).unwrap(),
    )
    .hash_password(PASSWORD.as_bytes())
    .unwrap()
    .to_string();
    sqlx::query("UPDATE users SET password_hash = $2 WHERE id = $1")
        .bind(user)
        .bind(&old)
        .execute(&app.db.owner)
        .await
        .unwrap();

    app.login(&email, PASSWORD).await;
    let upgraded: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(user)
        .fetch_one(&app.db.owner)
        .await
        .unwrap();
    assert!(upgraded.starts_with("$argon2id$v=19$m=47104,t=2,p=1$"));
    app.login(&email, PASSWORD).await;
}

#[tokio::test]
async fn login_e_auditado_sem_o_email_digitado() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let session = app.login(&email, PASSWORD).await;
    login(&app, &email, "senha errada").await;
    app.call(Method::POST, "/v1/auth/logout", None)
        .session(&session)
        .await;
    assert_eq!(
        app.audit_actions(user).await,
        ["auth.login", "auth.login_failed", "auth.logout"]
    );

    // O login certo revela o hash deste endereço, que nenhum outro teste usa.
    let ip = unique_ip();
    let typed = unique_email("senha-no-campo-errado");
    login(&app, &email, PASSWORD).with_ip(&ip).await;
    login(&app, &typed, "x").with_ip(&ip).await;
    let failures: Vec<(Option<Uuid>, Option<Uuid>, String)> = sqlx::query_as(
        "SELECT actor_user_id, entity_id, a::text FROM audit_logs a
         WHERE action = 'auth.login_failed'
           AND ip_hash = (SELECT ip_hash FROM audit_logs
                          WHERE actor_user_id = $1 AND action = 'auth.login'
                          ORDER BY id DESC LIMIT 1)",
    )
    .bind(user)
    .fetch_all(&app.db.owner)
    .await
    .unwrap();
    assert_eq!(failures.len(), 1);
    let (actor, entity, row) = &failures[0];
    assert_eq!((actor, entity), (&None, &None));
    assert!(!row.contains(&typed), "{row}");
}

#[tokio::test]
async fn limites_gerais() {
    let app = TestApp::new().await;
    for _ in 0..120 {
        let reply = app.call(Method::POST, "/v1/auth/logout", None).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
    }
    let public = app.call(Method::POST, "/v1/auth/logout", None).await;
    assert_eq!(public.problem(), LIMITED);

    let (_, email) = account(&app).await;
    let reply = login(&app, &email, PASSWORD).with_ip("198.51.100.1").await;
    let session = reply.session();
    for _ in 0..300 {
        assert_eq!(me(&app, &session).await.status, StatusCode::OK);
    }
    assert_eq!(me(&app, &session).await.problem(), LIMITED);
}

#[tokio::test]
async fn renomear_a_conta() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let session = app.login(&email, PASSWORD).await;
    let patch = |body| {
        app.call(Method::PATCH, "/v1/me", Some(body))
            .session(&session)
    };

    let renamed = patch(json!({ "name": " Ana Lima " })).await;
    assert_eq!(renamed.status, StatusCode::OK);
    assert_eq!(renamed.body["name"], "Ana Lima");
    let account = me(&app, &session).await.body;
    assert_eq!(account, without_tenants(&renamed.body));

    let invalid = patch(json!({ "name": "www.x.com" })).await;
    assert_eq!(invalid.field_errors()["name"], "invalid_characters");
    let other_field = patch(json!({ "name": "Ana", "email": "outro@x.com" })).await;
    assert_eq!(other_field.problem(), (422, "validation"));
    assert_eq!(me(&app, &session).await.body["email"], email);
}
