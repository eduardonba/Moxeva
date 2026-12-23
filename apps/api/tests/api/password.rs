//! Recuperar e trocar a senha.
use std::{future::IntoFuture, time::Duration};

use api::shared::secret::Secret;
use axum::http::{Method, StatusCode};
use serde_json::json;
use uuid::Uuid;

use crate::common::{
    app::{Call, PASSWORD, Reply, TestApp},
    unique_email,
};

const RESET: &str = "/v1/auth/password-reset";
const INSPECT: &str = "/v1/auth/password-reset/inspect";
const COMPLETE: &str = "/v1/auth/password-reset/complete";
const NEW_PASSWORD: &str = "outra frase bem longa";
const INVALID_LINK: (u16, &str) = (404, "invalid-link");
const NO_SESSION: (u16, &str) = (401, "unauthenticated");
const LIMITED: (u16, &str) = (429, "rate-limited");

async fn account(app: &TestApp) -> (Uuid, String) {
    let email = unique_email("ana");
    (app.create_user(&email, PASSWORD).await, email)
}

async fn request_link(app: &TestApp, email: &str) -> String {
    let reply = app.post(RESET, json!({ "email": email })).await;
    assert_eq!(reply.status, StatusCode::ACCEPTED);
    app.last_link(email).await
}

async fn complete(app: &TestApp, token: &str, password: &str) -> Reply {
    app.post(COMPLETE, json!({ "token": token, "password": password }))
        .await
}

fn login(app: &TestApp, email: &str, password: &str) -> Call {
    app.post(
        "/v1/auth/login",
        json!({ "email": email, "password": password }),
    )
}

fn change(app: &TestApp, session: &str, current: &str, new: &str) -> Call {
    let body = json!({ "current_password": current, "new_password": new });
    app.call(Method::PUT, "/v1/me/password", Some(body))
        .session(session)
}

async fn mail_kinds(app: &TestApp, email: &str) -> Vec<&'static str> {
    app.mails(email)
        .await
        .iter()
        .map(|mail| mail.kind)
        .collect()
}

#[tokio::test]
async fn pedido_e_identico_com_e_sem_conta() {
    let app = TestApp::new().await;
    let (_, existing) = account(&app).await;
    let unknown = unique_email("ninguem");
    let for_existing = app.post(RESET, json!({ "email": existing })).await;
    let for_unknown = app.post(RESET, json!({ "email": unknown })).await;
    assert_eq!(for_existing.status, StatusCode::ACCEPTED);
    assert_eq!(for_existing.fingerprint(), for_unknown.fingerprint());
    assert_eq!(mail_kinds(&app, &existing).await, ["password_reset"]);
    assert!(app.mails(&unknown).await.is_empty());
}

/// Qualquer um pode pedir cadastro com o e-mail de outra pessoa. Isso não pode impedir a dona da
/// conta de recuperar a senha.
#[tokio::test]
async fn cadastros_de_terceiros_nao_impedem_a_recuperacao() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    for _ in 0..4 {
        app.post("/v1/auth/signup", json!({ "email": email })).await;
    }
    let reply = app
        .post(RESET, json!({ "email": email }))
        .with_ip("198.51.100.1")
        .await;
    assert_eq!(reply.status, StatusCode::ACCEPTED);
    assert!(mail_kinds(&app, &email).await.contains(&"password_reset"));
}

/// O limite baixo é de cada endereço, exista ou não a conta. Outro endereço ainda consegue pedir.
#[tokio::test]
async fn quarto_pedido_do_mesmo_endereco_da_429_e_outro_ip_recebe() {
    let app = TestApp::new().await;
    let (_, existing) = account(&app).await;
    for email in [&existing, &unique_email("ninguem")] {
        let ask = || app.post(RESET, json!({ "email": email }));
        for _ in 0..3 {
            assert_eq!(ask().await.status, StatusCode::ACCEPTED);
        }
        assert_eq!(ask().await.problem(), LIMITED);
        let elsewhere = ask().with_ip("198.51.100.1").await;
        assert_eq!(elsewhere.status, StatusCode::ACCEPTED);
    }
    assert_eq!(app.mails(&existing).await.len(), 4);
}

#[tokio::test]
async fn teto_de_recuperacao_por_conta_e_silencioso() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    for request in 0..21 {
        let reply = app
            .post(RESET, json!({ "email": email }))
            .with_ip(&format!("198.51.100.{}", request / 3))
            .await;
        assert_eq!(reply.status, StatusCode::ACCEPTED);
        app.state.background.idle().await;
    }
    assert_eq!(app.mails(&email).await.len(), 20);
}

#[tokio::test]
async fn so_o_ultimo_link_funciona() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let first = request_link(&app, &email).await;
    let second = request_link(&app, &email).await;
    assert_eq!(
        complete(&app, &first, NEW_PASSWORD).await.problem(),
        INVALID_LINK
    );
    let inspected = app.post(INSPECT, json!({ "token": second })).await;
    assert_eq!(inspected.status, StatusCode::NO_CONTENT);
    let reply = complete(&app, &second, NEW_PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn link_vale_30_minutos_e_uma_vez() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let expired = request_link(&app, &email).await;
    let lifetime_ok: bool = sqlx::query_scalar(
        "SELECT expires_at - created_at = interval '30 minutes'
         FROM auth_tokens WHERE user_id = $1",
    )
    .bind(user)
    .fetch_one(&app.db.owner)
    .await
    .unwrap();
    assert!(lifetime_ok);
    sqlx::query("UPDATE auth_tokens SET expires_at = now() WHERE user_id = $1")
        .bind(user)
        .execute(&app.db.owner)
        .await
        .unwrap();
    let after_expiry = complete(&app, &expired, NEW_PASSWORD).await;

    let used = request_link(&app, &email).await;
    complete(&app, &used, NEW_PASSWORD).await;
    let after_use = complete(&app, &used, NEW_PASSWORD).await;
    assert_eq!(after_use.problem(), INVALID_LINK);
    assert_eq!(after_use.fingerprint(), after_expiry.fingerprint());
}

#[tokio::test]
async fn redefinir_encerra_todas_as_sessoes_e_avisa() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let sessions = [
        app.login(&email, PASSWORD).await,
        app.login(&email, PASSWORD).await,
    ];
    let token = request_link(&app, &email).await;
    let reply = complete(&app, &token, NEW_PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(reply.set_cookie(), None);
    for session in &sessions {
        let me = app.get("/v1/me").session(session).await;
        assert_eq!(me.problem(), NO_SESSION);
    }
    assert_eq!(
        mail_kinds(&app, &email).await,
        ["password_reset", "password_changed"]
    );
    assert!(
        app.audit_actions(user)
            .await
            .contains(&"auth.password_reset".to_owned())
    );
    assert_eq!(
        login(&app, &email, PASSWORD).await.status,
        StatusCode::UNAUTHORIZED
    );
    app.login(&email, NEW_PASSWORD).await;
}

#[tokio::test]
async fn redefinir_libera_conta_bloqueada() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    for _ in 0..10 {
        login(&app, &email, "senha errada").await;
    }
    assert_eq!(login(&app, &email, PASSWORD).await.problem(), LIMITED);
    let token = request_link(&app, &email).await;
    complete(&app, &token, NEW_PASSWORD).await;
    app.login(&email, NEW_PASSWORD).await;
}

#[tokio::test]
async fn link_de_uma_finalidade_nao_serve_para_outra() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let reset = request_link(&app, &email).await;
    let new_email = unique_email("nova");
    app.post("/v1/auth/signup", json!({ "email": new_email }))
        .await;
    let signup = app.last_link(&new_email).await;

    assert_eq!(
        complete(&app, &signup, NEW_PASSWORD).await.problem(),
        INVALID_LINK
    );
    let as_signup = app
        .post(
            "/v1/auth/signup/complete",
            json!({ "token": reset, "name": "Ana", "password": NEW_PASSWORD }),
        )
        .await;
    assert_eq!(as_signup.problem(), INVALID_LINK);
}

#[tokio::test]
async fn trocar_exige_a_senha_atual() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let session = app.login(&email, PASSWORD).await;
    for _ in 0..10 {
        let reply = change(&app, &session, "senha errada", NEW_PASSWORD).await;
        assert_eq!(reply.problem(), (422, "validation"));
        assert_eq!(reply.field_errors()["current_password"], "wrong_password");
    }
    let blocked = change(&app, &session, PASSWORD, NEW_PASSWORD).await;
    assert_eq!(blocked.problem(), LIMITED);
}

#[tokio::test]
async fn trocar_mantem_so_este_dispositivo_com_token_novo() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let old = app.login(&email, PASSWORD).await;
    let other = app.login(&email, PASSWORD).await;
    let link = request_link(&app, &email).await;

    let reply = change(&app, &old, PASSWORD, NEW_PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let renewed = reply.session();
    for session in [&old, &other] {
        let me = app.get("/v1/me").session(session).await;
        assert_eq!(me.problem(), NO_SESSION);
    }
    let me = app.get("/v1/me").session(&renewed).await;
    assert_eq!(me.status, StatusCode::OK);

    // Um link pedido antes da troca deixa de funcionar.
    assert_eq!(
        complete(&app, &link, PASSWORD).await.problem(),
        INVALID_LINK
    );
    assert_eq!(
        mail_kinds(&app, &email).await,
        ["password_reset", "password_changed"]
    );
    assert!(
        app.audit_actions(user)
            .await
            .contains(&"auth.password_changed".to_owned())
    );
    app.login(&email, NEW_PASSWORD).await;
}

#[tokio::test]
async fn senha_nova_segue_a_politica() {
    let app = TestApp::new().await;
    let (_, email) = account(&app).await;
    let session = app.login(&email, PASSWORD).await;
    let link = request_link(&app, &email).await;
    let local = email.split('@').next().unwrap();
    for (password, code) in [
        ("curta", "too_short"),
        ("1q2w3e4r5t6y", "common_password"),
        ("eu uso o Moxeva", "contains_brand"),
        (local, "contains_email"),
    ] {
        let changed = change(&app, &session, PASSWORD, password).await;
        assert_eq!(changed.field_errors()["new_password"], code);
        let reset = complete(&app, &link, password).await;
        assert_eq!(reset.field_errors()["password"], code);
    }
    // Nenhuma recusa gastou o link.
    let reply = complete(&app, &link, NEW_PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
}

/// Faz a requisição enquanto outra transação troca a senha. A requisição confere a senha antiga,
/// espera a troca terminar e só então grava.
async fn while_password_changes(app: &TestApp, user: Uuid, call: Call) -> Reply {
    let new_hash = app
        .state
        .passwords
        .hash(Secret::new("a senha que chegou antes"))
        .await
        .unwrap();
    let mut tx = app.db.owner.begin().await.unwrap();
    sqlx::query("UPDATE users SET password_hash = $2 WHERE id = $1")
        .bind(user)
        .bind(new_hash)
        .execute(&mut *tx)
        .await
        .unwrap();
    let request = tokio::spawn(call.into_future());
    let blocked = "SELECT EXISTS (SELECT 1 FROM pg_locks
                   WHERE NOT granted AND pg_backend_pid() = ANY(pg_blocking_pids(pid)))";
    while !request.is_finished()
        && !sqlx::query_scalar::<_, bool>(blocked)
            .fetch_one(&mut *tx)
            .await
            .unwrap()
    {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    tx.commit().await.unwrap();
    request.await.unwrap()
}

#[tokio::test]
async fn login_iniciado_antes_da_troca_de_senha_nao_entra() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let reply = while_password_changes(&app, user, login(&app, &email, PASSWORD)).await;
    assert_eq!(reply.problem(), (401, "invalid-credentials"));
    assert_eq!(reply.set_cookie(), None);
}

#[tokio::test]
async fn de_duas_trocas_ao_mesmo_tempo_so_a_primeira_vale() {
    let app = TestApp::new().await;
    let (user, email) = account(&app).await;
    let session = app.login(&email, PASSWORD).await;
    let call = change(&app, &session, PASSWORD, NEW_PASSWORD);
    let reply = while_password_changes(&app, user, call).await;
    assert_eq!(reply.field_errors()["current_password"], "wrong_password");

    let (user, email) = account(&app).await;
    let link = request_link(&app, &email).await;
    let call = app.post(COMPLETE, json!({ "token": link, "password": NEW_PASSWORD }));
    let reply = while_password_changes(&app, user, call).await;
    assert_eq!(reply.problem(), INVALID_LINK);
}
