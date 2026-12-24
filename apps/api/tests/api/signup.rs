//! Cadastro: link por e-mail, conta criada só depois da confirmação.
use crate::common::{
    app::{AUDIT_IP_KEY, PASSWORD, Reply, TestApp},
    unique_email, without_tenants,
};
use api::shared::background::Background;
use axum::http::{StatusCode, header};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::json;
use sha2::Sha256;
use uuid::Uuid;

const SIGNUP: &str = "/v1/auth/signup";
const INSPECT: &str = "/v1/auth/signup/inspect";
const COMPLETE: &str = "/v1/auth/signup/complete";
const INVALID_LINK: (u16, &str) = (404, "invalid-link");

async fn request_link(app: &TestApp, email: &str) -> String {
    let reply = app.post(SIGNUP, json!({ "email": email })).await;
    assert_eq!(reply.status, StatusCode::ACCEPTED);
    app.last_link(email).await
}

async fn complete(app: &TestApp, token: &str, name: &str, password: &str) -> Reply {
    app.post(
        COMPLETE,
        json!({ "token": token, "name": name, "password": password }),
    )
    .await
}

#[tokio::test]
async fn resposta_e_identica_com_e_sem_conta() {
    let app = TestApp::new().await;
    let (existing, new) = (unique_email("existe"), unique_email("nova"));
    app.create_user(&existing, PASSWORD).await;

    let for_existing = app.post(SIGNUP, json!({ "email": existing })).await;
    let for_new = app.post(SIGNUP, json!({ "email": new })).await;
    assert_eq!(for_existing.status, StatusCode::ACCEPTED);
    assert_eq!(for_existing.fingerprint(), for_new.fingerprint());

    assert_eq!(
        app.mails(&existing).await[0].kind,
        "already_registered",
        "quem já tem conta recebe um aviso"
    );
    assert_eq!(app.mails(&new).await[0].kind, "signup");
}

#[tokio::test]
async fn email_ignora_maiusculas_e_espacos() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    app.create_user(&email, PASSWORD).await;
    let typed = format!(" {} ", email.to_uppercase());
    app.post(SIGNUP, json!({ "email": typed })).await;
    assert_eq!(app.mails(&email).await[0].kind, "already_registered");
}

#[tokio::test]
async fn inspecionar_nao_gasta_o_link() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    let token = request_link(&app, &email).await;
    for _ in 0..2 {
        let reply = app.post(INSPECT, json!({ "token": token })).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.body, json!({ "email": email }));
    }
    let reply = complete(&app, &token, "Ana", PASSWORD).await;
    assert_eq!(reply.status, StatusCode::CREATED);
}

#[tokio::test]
async fn concluir_cria_conta_e_sessao() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    let token = request_link(&app, &email).await;
    let reply = complete(&app, &token, "  Ana Lima ", PASSWORD).await;

    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.body["name"], "Ana Lima");
    assert_eq!(reply.body["email"], email);
    let session = reply.session();
    assert_eq!(session.len(), 64);
    assert_eq!(
        reply.set_cookie().unwrap(),
        format!("__Host-sid={session}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=2592000")
    );

    let me = app.get("/v1/me").session(&session).await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body, without_tenants(&reply.body));
}

#[tokio::test]
async fn banco_guarda_so_o_hash_dos_tokens() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    let link = request_link(&app, &email).await;
    let session = complete(&app, &link, "Ana", PASSWORD).await.session();

    let dump: String = sqlx::query_scalar(
        "SELECT concat(
           (SELECT string_agg(t::text, '|') FROM auth_tokens t WHERE t.email = $1::citext), '|',
           (SELECT string_agg(s::text, '|') FROM user_sessions s JOIN users u ON u.id = s.user_id
            WHERE u.email = $1::citext))",
    )
    .bind(&email)
    .fetch_one(&app.db.owner)
    .await
    .unwrap();
    assert!(dump.contains(&email) && dump.contains("Navegador de teste"));
    for token in [&link, &session] {
        assert!(!dump.contains(token.as_str()));
        // bytea aparece em hexadecimal: um token gravado como bytes também seria visto.
        let as_bytes: String = token.bytes().map(|byte| format!("{byte:02x}")).collect();
        assert!(!dump.contains(&as_bytes));
    }
}

#[tokio::test]
async fn senha_recusada_nao_gasta_o_link() {
    let app = TestApp::new().await;
    let token = request_link(&app, &unique_email("ana")).await;
    for (password, code) in [
        ("curta", "too_short"),
        ("1q2w3e4r5t6y", "common_password"),
        ("minha moxeva 2026", "contains_brand"),
        ("", "required"),
    ] {
        let reply = complete(&app, &token, "Ana", password).await;
        assert_eq!(reply.problem(), (422, "validation"));
        assert_eq!(reply.field_errors()["password"], code);
    }
    let reply = complete(&app, &token, "Ana", PASSWORD).await;
    assert_eq!(reply.status, StatusCode::CREATED);
}

#[tokio::test]
async fn link_usado_vencido_ou_inventado_tem_a_mesma_resposta() {
    let app = TestApp::new().await;
    let used = request_link(&app, &unique_email("usado")).await;
    complete(&app, &used, "Ana", PASSWORD).await;

    let email = unique_email("vencido");
    let expired = request_link(&app, &email).await;
    sqlx::query("UPDATE auth_tokens SET expires_at = now() WHERE email = $1::citext")
        .bind(&email)
        .execute(&app.db.owner)
        .await
        .unwrap();

    let mut replies = Vec::new();
    for token in [&used, &expired, &"a".repeat(64), &"../etc".to_owned()] {
        let inspected = app.post(INSPECT, json!({ "token": token })).await;
        assert_eq!(inspected.problem(), INVALID_LINK);
        replies.push(complete(&app, token, "Ana", PASSWORD).await.fingerprint());
    }
    assert_eq!(replies[0].0, StatusCode::NOT_FOUND);
    assert!(replies.windows(2).all(|pair| pair[0] == pair[1]));
}

#[tokio::test]
async fn dois_envios_ao_mesmo_tempo_criam_uma_conta() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    let token = request_link(&app, &email).await;
    let (a, b) = tokio::join!(
        complete(&app, &token, "Ana", PASSWORD),
        complete(&app, &token, "Ana", PASSWORD)
    );
    let mut statuses = [a.status.as_u16(), b.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [201, 404]);

    let accounts: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE email = $1::citext")
        .bind(&email)
        .fetch_one(&app.db.owner)
        .await
        .unwrap();
    assert_eq!(accounts, 1);
}

#[tokio::test]
async fn conta_criada_no_meio_tempo_nao_e_sobrescrita() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    let token = request_link(&app, &email).await;
    app.create_user(&email, PASSWORD).await;
    let reply = complete(&app, &token, "Outra pessoa", "outra frase bem longa").await;
    assert_eq!(reply.problem(), INVALID_LINK);
    app.login(&email, PASSWORD).await;
}

#[tokio::test]
async fn novo_pedido_invalida_o_link_anterior() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    let first = request_link(&app, &email).await;
    let second = request_link(&app, &email).await;
    assert_ne!(first, second);
    let old = app.post(INSPECT, json!({ "token": first })).await;
    assert_eq!(old.problem(), INVALID_LINK);
    let new = app.post(INSPECT, json!({ "token": second })).await;
    assert_eq!(new.status, StatusCode::OK);
}

#[tokio::test]
async fn dados_invalidos_sao_recusados() {
    let app = TestApp::new().await;
    for email in ["", "ana", "ana@", "@x.com"] {
        let reply = app.post(SIGNUP, json!({ "email": email })).await;
        assert_eq!(reply.problem(), (422, "validation"), "{email}");
        assert!(reply.field_errors().contains_key("email"));
    }
    let token = "a".repeat(64);
    for name in ["", "www.x.com", "a://b", "a\u{0}b"] {
        let reply = complete(&app, &token, name, PASSWORD).await;
        assert!(reply.field_errors().contains_key("name"), "{name:?}");
    }
    let extra = json!({ "email": unique_email("ana"), "role": "owner" });
    assert_eq!(app.post(SIGNUP, extra).await.problem(), (422, "validation"));
}

#[tokio::test]
async fn limite_por_email_e_silencioso() {
    let app = TestApp::new().await;
    let email = unique_email("ana");
    for _ in 0..4 {
        let reply = app.post(SIGNUP, json!({ "email": email })).await;
        assert_eq!(reply.status, StatusCode::ACCEPTED);
    }
    assert_eq!(app.mails(&email).await.len(), 3);
}

/// Sem vaga para tarefas de fundo nada é buscado nem enviado: a prova de que a resposta sai antes
/// da busca e não demora mais para quem tem conta.
#[tokio::test]
async fn resposta_sai_antes_de_procurar_a_conta() {
    let app = TestApp::with(|state| state.background = Background::new(0)).await;
    let email = unique_email("ana");
    let user = app.create_user(&email, PASSWORD).await;
    for path in [SIGNUP, "/v1/auth/password-reset"] {
        for email in [&email, &unique_email("ninguem")] {
            let reply = app.post(path, json!({ "email": email })).await;
            assert_eq!(reply.status, StatusCode::ACCEPTED, "{path}");
            assert!(app.mails(email).await.is_empty(), "{path}");
        }
    }
    let tokens: i64 =
        sqlx::query_scalar("SELECT count(*) FROM auth_tokens WHERE user_id = $1 OR email = $2")
            .bind(user)
            .bind(&email)
            .fetch_one(&app.db.owner)
            .await
            .unwrap();
    assert_eq!(tokens, 0);
}

#[tokio::test]
async fn limite_por_ip_responde_429() {
    let app = TestApp::new().await;
    for _ in 0..20 {
        let reply = app
            .post(SIGNUP, json!({ "email": unique_email("ip") }))
            .await;
        assert_eq!(reply.status, StatusCode::ACCEPTED);
    }
    let body = json!({ "email": unique_email("ip") });
    let blocked = app.post(SIGNUP, body.clone()).await;
    assert_eq!(blocked.problem(), (429, "rate-limited"));
    let wait: u64 = blocked.headers[header::RETRY_AFTER]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((3500..=3600).contains(&wait), "{wait}");
    let other = app.post(SIGNUP, body).with_ip("203.0.113.99").await;
    assert_eq!(other.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn cadastro_e_auditado_sem_revelar_o_ip() {
    let app = TestApp::new().await;
    let token = request_link(&app, &unique_email("ana")).await;
    let reply = complete(&app, &token, "Ana", PASSWORD).await;
    let user: Uuid = reply.body["id"].as_str().unwrap().parse().unwrap();

    let (action, actor, ip_hash): (String, Option<Uuid>, Vec<u8>) = sqlx::query_as(
        "SELECT action, actor_user_id, ip_hash FROM audit_logs WHERE entity_id = $1",
    )
    .bind(user)
    .fetch_one(&app.db.owner)
    .await
    .unwrap();
    assert_eq!((action.as_str(), actor), ("auth.signup", Some(user)));
    let mut mac = Hmac::<Sha256>::new_from_slice(AUDIT_IP_KEY.as_bytes()).unwrap();
    mac.update(b"203.0.113.10");
    assert_eq!(ip_hash, mac.finalize().into_bytes().to_vec());
}
