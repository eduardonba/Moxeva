//! Abrir e aceitar um convite: só vale para o e-mail convidado, uma vez, e o link diz tudo.
use axum::http::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{
    TestTenant,
    app::{PASSWORD, Reply, TestApp},
    unique_email,
};

const INSPECT: &str = "/v1/invitations/inspect";
const ACCEPT: &str = "/v1/invitations/accept";
const SIGNUP: &str = "/v1/invitations/signup";
const INVALID_LINK: (u16, &str) = (404, "invalid-link");

pub async fn inspect(app: &TestApp, token: &str) -> Reply {
    app.post(INSPECT, json!({ "token": token })).await
}

pub async fn accept(app: &TestApp, session: &str, token: &str) -> Reply {
    app.post(ACCEPT, json!({ "token": token }))
        .session(session)
        .await
}

pub async fn signup(app: &TestApp, token: &str, password: &str) -> Reply {
    let body = json!({ "token": token, "name": "Bia Souza", "password": password });
    app.post(SIGNUP, body).await
}

/// Função na empresa, vista pela API com esta sessão.
async fn role_in(app: &TestApp, session: &str, tenant: &TestTenant) -> Value {
    let reply = app
        .get(&format!("/v1/t/{}", tenant.slug))
        .session(session)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    reply.body["role"].clone()
}

pub async fn count_accounts(app: &TestApp, email: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM users WHERE email = $1::citext")
        .bind(email)
        .fetch_one(&app.db.app)
        .await
        .unwrap()
}

/// Quantas pessoas a empresa tem, em qualquer função.
async fn count_members(app: &TestApp, tenant: &TestTenant) -> i64 {
    let mut tx = app.db.context(Some(tenant.id), None).await;
    sqlx::query_scalar("SELECT count(*) FROM tenant_memberships")
        .fetch_one(&mut *tx)
        .await
        .unwrap()
}

#[tokio::test]
async fn abrir_nao_gasta_o_convite() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (_, existing) = app.db.person("Bia").await;
    for (email, has_account) in [(existing, true), (unique_email("nova"), false)] {
        let (_, token) = app.db.invite(&tenant, owner.user, &email, "sales").await;
        for _ in 0..2 {
            let reply = inspect(&app, token.expose()).await;
            assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
            let expected = json!({
                "tenant": "Empresa de teste",
                "invited_by": "owner",
                "role": "sales",
                "email": email,
                "has_account": has_account,
            });
            assert_eq!(reply.body, expected);
        }
    }
}

#[tokio::test]
async fn link_que_nao_vale_responde_sempre_igual() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (bia, email) = app.db.person("Bia").await;
    let session = app.session_for(bia).await;
    let mut links = vec!["a".repeat(64), "../etc".to_owned(), String::new()];
    for sql in [
        "UPDATE tenant_invitations SET accepted_at = now() WHERE id = $1",
        "UPDATE tenant_invitations SET revoked_at = now() WHERE id = $1",
        "UPDATE tenant_invitations SET expires_at = now() WHERE id = $1",
    ] {
        let (id, token) = app.db.invite(&tenant, owner.user, &email, "sales").await;
        let mut tx = app.db.as_owner(&tenant).await;
        sqlx::query(sql).bind(id).execute(&mut *tx).await.unwrap();
        tx.commit().await.unwrap();
        links.push(token.expose().to_owned());
    }
    let mut replies = Vec::new();
    for link in &links {
        for reply in [
            inspect(&app, link).await,
            accept(&app, &session, link).await,
            signup(&app, link, PASSWORD).await,
        ] {
            assert_eq!(reply.problem(), INVALID_LINK, "{link}");
            replies.push(reply.fingerprint());
        }
    }
    assert!(replies.windows(2).all(|pair| pair[0] == pair[1]));
    assert_eq!(count_members(&app, &tenant).await, 1);
}

#[tokio::test]
async fn aceitar_com_o_email_convidado() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (bia, email) = app.db.person("Bia").await;
    let (id, token) = app.db.invite(&tenant, owner.user, &email, "sales").await;
    let old = app.session_for(bia).await;

    let reply = accept(&app, &old, token.expose()).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body, json!({ "slug": tenant.slug }));
    let new = reply.session();
    assert_eq!(
        app.get("/v1/me").session(&old).await.problem(),
        (401, "unauthenticated")
    );
    assert_eq!(role_in(&app, &new, &tenant).await, "sales");

    assert_eq!(
        app.db.events(tenant.id).await,
        [(
            "invitation.accepted".to_owned(),
            Some(bia),
            json!({ "role": "sales" })
        )]
    );
    assert_eq!(app.audit_actions(id).await, ["invitation.accepted"]);
    // Usado, o convite sai da lista.
    assert!(app.db.open_invitations(&tenant).await.is_empty());
}

#[tokio::test]
async fn aceitar_com_outro_email() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (bia, email) = app.db.person("Bia").await;
    let caio = app.session_for(app.db.user().await).await;
    let (_, token) = app.db.invite(&tenant, owner.user, &email, "sales").await;

    let reply = accept(&app, &caio, token.expose()).await;
    assert_eq!(reply.problem(), (409, "invitation-other-email"));
    assert_eq!(reply.set_cookie(), None);
    assert_eq!(count_members(&app, &tenant).await, 1);

    let reply = accept(&app, &app.session_for(bia).await, token.expose()).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
}

#[tokio::test]
async fn email_com_maiusculas() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (bia, email) = app.db.person("Bia").await;
    let typed = email.to_uppercase();
    let (_, token) = app.db.invite(&tenant, owner.user, &typed, "viewer").await;
    assert_eq!(
        inspect(&app, token.expose()).await.body["has_account"],
        true
    );
    let reply = accept(&app, &app.session_for(bia).await, token.expose()).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
}

#[tokio::test]
async fn criar_conta_pelo_convite() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let email = unique_email("bia");
    let (_, token) = app.db.invite(&tenant, owner.user, &email, "sales").await;

    let weak = signup(&app, token.expose(), "curta").await;
    assert_eq!(weak.problem(), (422, "validation"));
    assert_eq!(weak.field_errors()["password"], "too_short");
    assert_eq!(count_accounts(&app, &email).await, 0);

    let reply = signup(&app, token.expose(), PASSWORD).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    assert_eq!(reply.body, json!({ "slug": tenant.slug }));
    let session = reply.session();
    assert_eq!(role_in(&app, &session, &tenant).await, "sales");
    let me = app.get("/v1/me").session(&session).await;
    assert_eq!(me.body["name"], "Bia Souza");
    assert_eq!(me.body["email"], email);
    app.login(&email, PASSWORD).await;

    let user: Uuid = me.body["id"].as_str().unwrap().parse().unwrap();
    // O cadastro é da pessoa, e não da empresa: só o aceite aparece na trilha dela.
    assert_eq!(
        app.db.events(tenant.id).await,
        [(
            "invitation.accepted".to_owned(),
            Some(user),
            json!({ "role": "sales" })
        )]
    );
    assert_eq!(
        app.audit_actions(user).await,
        ["auth.signup", "invitation.accepted", "auth.login"]
    );
}

#[tokio::test]
async fn convite_de_quem_ja_tem_conta_nao_cria_outra() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let email = unique_email("bia");
    app.create_user(&email, PASSWORD).await;
    let (id, token) = app
        .db
        .invite(&tenant, owner.user, &email.to_uppercase(), "sales")
        .await;
    let reply = signup(&app, token.expose(), "outra frase bem longa").await;
    assert_eq!(reply.problem(), (409, "account-exists"));
    assert_eq!(reply.set_cookie(), None);

    let session = app.login(&email, PASSWORD).await;
    let me = app.get("/v1/me").session(&session).await;
    assert_eq!(me.body["name"], "Ana");
    assert_eq!(me.body["tenants"], json!([]));
    assert_eq!(app.db.open_invitations(&tenant).await, [id]);
}

/// Clique duplo ou duas abas: o mesmo cookie manda o mesmo convite duas vezes.
#[tokio::test]
async fn aceitar_duas_vezes_ao_mesmo_tempo() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (bia, email) = app.db.person("Bia").await;
    let (_, token) = app.db.invite(&tenant, owner.user, &email, "sales").await;
    let session = app.session_for(bia).await;
    let (a, b) = app
        .db
        .race(
            app.db.lock_tenant(&tenant).await,
            accept(&app, &session, token.expose()),
            accept(&app, &session, token.expose()),
        )
        .await;
    let (first, second) = if a.status == StatusCode::OK {
        (a, b)
    } else {
        (b, a)
    };
    assert_eq!(first.status, StatusCode::OK, "{:?}", first.body);
    assert_eq!(second.problem(), INVALID_LINK);
    assert_eq!(count_members(&app, &tenant).await, 2);
    assert_eq!(app.db.events(tenant.id).await.len(), 1);
    // O cookie que a pessoa recebeu é o que vale.
    assert_eq!(role_in(&app, &first.session(), &tenant).await, "sales");
}

#[tokio::test]
async fn dois_cadastros_ao_mesmo_tempo_criam_uma_conta() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let email = unique_email("bia");
    let (_, token) = app.db.invite(&tenant, owner.user, &email, "sales").await;
    let (a, b) = tokio::join!(
        signup(&app, token.expose(), PASSWORD),
        signup(&app, token.expose(), PASSWORD),
    );
    let mut statuses = [a.status.as_u16(), b.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses[0], 201, "{:?} {:?}", a.body, b.body);
    // Depende de até onde o primeiro chegou, mas nunca é um erro interno.
    assert!(matches!(statuses[1], 404 | 409), "{statuses:?}");
    assert_eq!(count_accounts(&app, &email).await, 1);
    assert_eq!(count_members(&app, &tenant).await, 2);
}

#[tokio::test]
async fn cancelado_enquanto_aceita() {
    let app = TestApp::new().await;
    let (tenant, _) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    let (bia, bia_email) = app.db.person("Bia").await;
    let new = unique_email("nova");
    let (_, for_bia) = app
        .db
        .invite(&tenant, admin.user, &bia_email, "sales")
        .await;
    let (_, for_new) = app.db.invite(&tenant, admin.user, &new, "sales").await;
    let session = app.session_for(bia).await;

    let mut gate = app.db.lock_tenant(&tenant).await;
    for sql in [
        "UPDATE tenant_invitations SET revoked_at = now() WHERE invited_by = $1",
        "DELETE FROM tenant_memberships WHERE user_id = $1",
    ] {
        sqlx::query(sql)
            .bind(admin.user)
            .execute(&mut *gate)
            .await
            .unwrap();
    }
    let release = async {
        app.db.wait_blocked(&mut gate, 2).await;
        gate.commit().await.unwrap();
    };
    let (accepted, created, ()) = tokio::join!(
        accept(&app, &session, for_bia.expose()),
        signup(&app, for_new.expose(), PASSWORD),
        release,
    );
    assert_eq!(accepted.problem(), INVALID_LINK);
    assert_eq!(created.problem(), INVALID_LINK);
    assert_eq!(count_members(&app, &tenant).await, 1);
    assert_eq!(count_accounts(&app, &new).await, 0);
    assert_eq!(app.db.count_role(&tenant, "owner").await, 1);
    // O convite não valeu, então a sessão continua a mesma.
    let me = app.get("/v1/me").session(&session).await;
    assert_eq!(me.status, StatusCode::OK, "{:?}", me.body);
}

/// Quem já participa, por outro convite ou por ter criado a empresa, não ganha outra função.
#[tokio::test]
async fn quem_ja_participa_nao_muda_de_funcao() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let bia = app.joins(&tenant, "viewer").await;
    let (_, token) = app
        .db
        .invite(&tenant, owner.user, &bia.email, "admin")
        .await;
    let reply = accept(&app, &bia.session, token.expose()).await;
    assert_eq!(reply.problem(), INVALID_LINK);
    let (_, role) = app.db.membership(&tenant, bia.user).await.unwrap();
    assert_eq!(role, "viewer");
}

#[tokio::test]
async fn corpo_nao_escolhe_a_funcao() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (bia, email) = app.db.person("Bia").await;
    let session = app.session_for(bia).await;
    let (_, token) = app.db.invite(&tenant, owner.user, &email, "viewer").await;
    for (field, value) in [("role", "owner"), ("tenant", "outra"), ("email", "x@x.com")] {
        let mut minimal = json!({ "token": token.expose() });
        minimal[field] = value.into();
        let mut full = minimal.clone();
        full["name"] = "Bia".into();
        full["password"] = PASSWORD.into();
        for (path, body) in [(INSPECT, &minimal), (ACCEPT, &minimal), (SIGNUP, &full)] {
            let reply = app.post(path, body.clone()).session(&session).await;
            assert_eq!(reply.problem(), (422, "validation"), "{path} {field}");
        }
    }
    assert_eq!(count_members(&app, &tenant).await, 1);
}

#[tokio::test]
async fn limite_por_ip() {
    let app = TestApp::new().await;
    let session = app.session_for(app.db.user().await).await;
    let link = "a".repeat(64);
    for _ in 0..10 {
        for reply in [
            inspect(&app, &link).await,
            accept(&app, &session, &link).await,
            signup(&app, &link, PASSWORD).await,
        ] {
            assert_eq!(reply.problem(), INVALID_LINK);
        }
    }
    for reply in [
        inspect(&app, &link).await,
        accept(&app, &session, &link).await,
        signup(&app, &link, PASSWORD).await,
    ] {
        assert_eq!(reply.problem(), (429, "rate-limited"));
    }
}
