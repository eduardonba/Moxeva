//! Quem entra na administração do Moxeva, e o que os outros recebem: a resposta de um endereço que
//! não existe.
use api::modules::platform::command::{grant, revoke};
use axum::http::{HeaderMap, Method, StatusCode, header};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

use crate::{
    access::{concrete, declared_routes},
    common::{
        app::{Admin, PASSWORD, Reply, TestApp},
        options, prepared_pool, unique_email,
    },
};

const SESSION: &str = "/v1/admin/session";

/// As rotas da administração, com um endereço de empresa que existe.
fn admin_routes(slug: &str) -> Vec<(Method, String)> {
    declared_routes()
        .into_iter()
        .filter(|(_, path, _)| path.starts_with("/v1/admin"))
        .map(|(method, path, _)| (method, concrete(&path, slug)))
        .collect()
}

/// O que dá para comparar entre duas respostas: tudo, menos o identificador do pedido.
fn visible(reply: Reply) -> (StatusCode, String, HeaderMap) {
    let mut headers = reply.headers;
    headers.remove("x-request-id").unwrap();
    (reply.status, reply.text, headers)
}

#[tokio::test]
async fn toda_rota_da_administracao_e_404_para_os_outros() {
    let app = TestApp::new().await;
    let (owner, tenant) = app.member("owner").await;
    let viewer = app.joins(&tenant, "viewer").await.session;
    let admin = app.platform_admin().await;
    let mut paths: Vec<String> = admin_routes(&tenant.slug)
        .into_iter()
        .map(|(_, path)| path)
        .collect();
    paths.dedup();
    assert!(!paths.is_empty());
    let invented = "11".repeat(32);
    let people = [
        None,
        Some((owner.as_str(), None)),
        Some((viewer.as_str(), None)),
        // Com o cookie da administração de outra pessoa, e com uma sessão que não existe.
        Some((owner.as_str(), Some(admin.admin.as_str()))),
        Some((invented.as_str(), Some(admin.admin.as_str()))),
    ];
    for path in &paths {
        for method in ["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"] {
            let method: Method = method.parse().unwrap();
            for person in &people {
                let send = async |path: &str| {
                    let mut call = app.call(method.clone(), path, Some(json!({ "plan": 1 })));
                    if let Some((session, admin)) = person {
                        call = call.session(session);
                        if let Some(admin) = admin {
                            call = call.admin(admin);
                        }
                    }
                    visible(call.await)
                };
                let (found, missing) = (send(path).await, send("/v1/nao-existe").await);
                assert_eq!(found, missing, "{method} {path} {person:?}");
                assert_eq!(found.0, StatusCode::NOT_FOUND, "{method} {path}");
            }
        }
    }
}

/// Quem administra também não descobre nada com o método errado.
#[tokio::test]
async fn metodo_errado_e_404() {
    let app = TestApp::new().await;
    let admin = app.platform_admin().await;
    let reply = app.as_admin(Method::PATCH, SESSION, None, &admin).await;
    assert_eq!(reply.problem(), (404, "not-found"));
    assert!(reply.headers.get(header::ALLOW).is_none());
}

#[tokio::test]
async fn nenhuma_rota_concede_o_acesso() {
    let app = TestApp::new().await;
    let (tenant, person) = app.founded().await;
    for (method, path) in admin_routes(&tenant.slug) {
        // Uma por rota: uma delas fecha a administração.
        let admin = app.platform_admin().await;
        let body = json!({ "password": PASSWORD, "email": person.email, "user_id": person.user,
                           "plan": "team", "reason": "other" });
        app.as_admin(method, &path, Some(body), &admin).await;
        let granted: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM platform_admins WHERE user_id = $1)")
                .bind(person.user)
                .fetch_one(&app.db.owner)
                .await
                .unwrap();
        assert!(!granted, "{path}");
    }
}

/// A sessão comum e, com a senha certa, a da administração.
async fn enter(app: &TestApp, session: &str, password: &str) -> Reply {
    app.post(SESSION, json!({ "password": password }))
        .session(session)
        .await
}

fn admin_token(reply: &Reply) -> String {
    let cookie = reply.set_cookie().unwrap();
    let (value, attributes) = cookie
        .strip_prefix("__Host-admin=")
        .unwrap()
        .split_once("; ")
        .unwrap();
    assert_eq!(
        attributes,
        "Path=/; HttpOnly; Secure; SameSite=Strict; Max-Age=28800"
    );
    value.to_owned()
}

/// Conta com senha de verdade, que administra: a pessoa, o e-mail e a sessão comum.
async fn administrator(app: &TestApp) -> (Uuid, String, String) {
    let email = unique_email("dona");
    let user = app.create_user(&email, PASSWORD).await;
    grant(&app.db.owner, &email).await.unwrap();
    let session = app.login(&email, PASSWORD).await;
    (user, email, session)
}

/// O que a administração registrou sobre a pessoa depois do acesso dado, e quem fez.
async fn events(app: &TestApp, user: Uuid) -> Vec<(String, Option<Uuid>)> {
    sqlx::query_as(
        "SELECT action, actor_user_id FROM audit_logs
         WHERE entity_type = 'user' AND entity_id = $1 AND actor_user_id IS NOT NULL ORDER BY id",
    )
    .bind(user)
    .fetch_all(&app.db.admin)
    .await
    .unwrap()
}

async fn is_open(app: &TestApp, session: &str, admin: &str) -> Value {
    let reply = app.get(SESSION).session(session).admin(admin).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    reply.body["open"].clone()
}

#[tokio::test]
async fn entra_com_a_senha_e_sai_sem_sair_da_conta() {
    let app = TestApp::new().await;
    let (user, email, session) = administrator(&app).await;
    let before = app.get(SESSION).session(&session).await;
    assert_eq!(
        before.body,
        json!({ "name": "Ana", "email": email, "open": false })
    );

    let reply = enter(&app, &session, PASSWORD).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    let first = admin_token(&reply);
    assert_eq!(is_open(&app, &session, &first).await, true);
    // Entrar de novo troca o token: o antigo para de valer.
    let second = admin_token(&enter(&app, &session, PASSWORD).await);
    assert_eq!(is_open(&app, &session, &first).await, false);
    assert_eq!(is_open(&app, &session, &second).await, true);

    let left = app
        .call(Method::DELETE, SESSION, None)
        .session(&session)
        .admin(&second)
        .await;
    assert_eq!(left.status, StatusCode::NO_CONTENT);
    assert!(left.set_cookie().unwrap().contains("Max-Age=0"));
    assert_eq!(is_open(&app, &session, &second).await, false);
    assert_eq!(app.get("/v1/me").session(&session).await.status, 200);
    let login = ("platform.login".to_owned(), Some(user));
    assert_eq!(events(&app, user).await, [login.clone(), login]);
}

#[tokio::test]
async fn sessao_comum_nao_abre_a_administracao() {
    let app = TestApp::new().await;
    let (_, tenant) = app.member("owner").await;
    let admin = app.platform_admin().await;
    for (method, path) in admin_routes(&tenant.slug) {
        if path == SESSION {
            continue;
        }
        let reply = app
            .call(method.clone(), &path, None)
            .session(&admin.session)
            .await;
        assert_eq!(
            reply.problem(),
            (401, "admin-session-required"),
            "{method} {path}"
        );
    }
}

#[tokio::test]
async fn cookie_sozinho_nao_serve() {
    let app = TestApp::new().await;
    let [ana, bia] = [app.platform_admin().await, app.platform_admin().await];
    let alone = app.get(SESSION).admin(&ana.admin).await;
    assert_eq!(alone.problem(), (404, "not-found"));
    // Com a sessão de outra pessoa que administra, e com outra sessão da mesma pessoa.
    assert_eq!(is_open(&app, &bia.session, &ana.admin).await, false);
    let other = app.session_for(ana.user).await;
    assert_eq!(is_open(&app, &other, &ana.admin).await, false);
    assert_eq!(is_open(&app, &ana.session, &ana.admin).await, true);
}

/// Empurra as datas da sessão para trás.
async fn age(app: &TestApp, who: &Admin, change: &'static str) {
    let done = sqlx::query(change)
        .bind(who.user)
        .execute(&app.db.owner)
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 1);
}

#[tokio::test]
async fn vence_em_30_minutos_e_em_8_horas() {
    const IDLE: &str = "UPDATE platform_sessions SET last_seen_at = now() - interval '31 minutes'
                        WHERE user_id = $1";
    const ALMOST_IDLE: &str = "UPDATE platform_sessions
                               SET last_seen_at = now() - interval '29 minutes' WHERE user_id = $1";
    const OLD: &str = "UPDATE platform_sessions
                       SET created_at = now() - interval '8 hours 1 minute',
                           expires_at = now() - interval '1 minute' WHERE user_id = $1";
    let app = TestApp::new().await;

    let who = app.platform_admin().await;
    age(&app, &who, ALMOST_IDLE).await;
    assert_eq!(is_open(&app, &who.session, &who.admin).await, true);
    // O uso adiou: mais 29 minutos e ainda vale.
    let seen: bool = sqlx::query_scalar(
        "SELECT last_seen_at > now() - interval '1 minute' FROM platform_sessions
         WHERE user_id = $1",
    )
    .bind(who.user)
    .fetch_one(&app.db.admin)
    .await
    .unwrap();
    assert!(seen);
    age(&app, &who, IDLE).await;
    assert_eq!(is_open(&app, &who.session, &who.admin).await, false);

    // Em uso contínuo, também acaba.
    let who = app.platform_admin().await;
    age(&app, &who, OLD).await;
    assert_eq!(is_open(&app, &who.session, &who.admin).await, false);
}

async fn open_sessions(app: &TestApp, user: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM platform_sessions WHERE user_id = $1")
        .bind(user)
        .fetch_one(&app.db.admin)
        .await
        .unwrap()
}

#[tokio::test]
async fn sair_trocar_a_senha_e_redefinir_encerram() {
    let app = TestApp::new().await;
    let (user, email, mut session) = administrator(&app).await;
    let mut password = PASSWORD.to_owned();
    for step in ["sair", "trocar", "redefinir"] {
        let admin = admin_token(&enter(&app, &session, &password).await);
        assert_eq!(open_sessions(&app, user).await, 1, "{step}");
        let new = format!("outra frase bem longa, {step}");
        let reply = match step {
            "sair" => {
                app.post("/v1/auth/logout", json!({}))
                    .session(&session)
                    .await
            }
            "trocar" => {
                let body = json!({ "current_password": password, "new_password": new });
                app.call(Method::PUT, "/v1/me/password", Some(body))
                    .session(&session)
                    .await
            }
            _ => {
                app.post("/v1/auth/password-reset", json!({ "email": email }))
                    .await;
                let body = json!({ "token": app.last_link(&email).await, "password": new });
                app.post("/v1/auth/password-reset/complete", body).await
            }
        };
        assert!(reply.status.is_success(), "{step}: {:?}", reply.body);
        if step != "sair" {
            password = new;
        }
        assert_eq!(open_sessions(&app, user).await, 0, "{step}");
        // A sessão nova, da mesma pessoa, não herda a administração.
        session = app.login(&email, &password).await;
        assert_eq!(is_open(&app, &session, &admin).await, false, "{step}");
    }
}

#[tokio::test]
async fn tirar_encerra_a_sessao_aberta() {
    let app = TestApp::new().await;
    let who = app.platform_admin().await;
    assert_eq!(is_open(&app, &who.session, &who.admin).await, true);
    revoke(&app.db.owner, &who.email).await.unwrap();
    let reply = app.as_admin(Method::GET, SESSION, None, &who).await;
    assert_eq!(reply.problem(), (404, "not-found"));
    // Dar de novo não reabre a que estava aberta.
    grant(&app.db.owner, &who.email).await.unwrap();
    assert_eq!(is_open(&app, &who.session, &who.admin).await, false);
}

#[tokio::test]
async fn cinco_senhas_erradas() {
    let app = TestApp::new().await;
    let (user, email, session) = administrator(&app).await;
    let empty = enter(&app, &session, "").await;
    assert_eq!(empty.problem(), (422, "validation"));
    for _ in 0..4 {
        let reply = enter(&app, &session, "senha errada").await;
        assert_eq!(reply.problem(), (401, "invalid-credentials"));
        assert!(reply.set_cookie().is_none());
    }
    // A certa não conta como tentativa.
    for _ in 0..3 {
        assert_eq!(enter(&app, &session, PASSWORD).await.status, 204);
    }
    let fifth = enter(&app, &session, "senha errada").await;
    assert_eq!(fifth.problem(), (401, "invalid-credentials"));
    // A partir daqui, nem a certa entra, e trocar de endereço não ajuda.
    for (password, ip) in [("senha errada", "203.0.113.10"), (PASSWORD, "203.0.113.99")] {
        let reply = app
            .post(SESSION, json!({ "password": password }))
            .session(&session)
            .with_ip(ip)
            .await;
        assert_eq!(reply.problem(), (429, "rate-limited"));
        assert!(reply.headers.contains_key(header::RETRY_AFTER));
    }
    let failed = events(&app, user)
        .await
        .into_iter()
        .filter(|event| event.0 == "platform.login_failed")
        .collect::<Vec<_>>();
    assert_eq!(
        failed,
        vec![("platform.login_failed".to_owned(), Some(user)); 5]
    );
    // A conta comum continua entrando.
    app.login(&email, PASSWORD).await;
}

#[tokio::test]
async fn entrar_e_registrado_ou_nao_entra() {
    let broken = prepared_pool(
        options(),
        2,
        "SET ROLE app_admin; SET search_path = sem_auditoria, public",
    );
    let app = TestApp::with(|state| state.admin = Some(broken)).await;
    app.db.break_audit().await;
    let (user, _, session) = administrator(&app).await;
    for password in [PASSWORD, "senha errada"] {
        let reply = enter(&app, &session, password).await;
        assert_eq!(reply.problem(), (500, "internal-error"));
        assert!(reply.set_cookie().is_none());
    }
    assert_eq!(open_sessions(&app, user).await, 0);
}

#[tokio::test]
async fn sem_a_conexao_da_administracao_nada_existe() {
    // Desligada, e ligada com um banco que não responde: o resto da API não sente.
    let nowhere = PgPoolOptions::new()
        .acquire_timeout(std::time::Duration::from_millis(200))
        .connect_lazy("postgres://app_admin:nada@127.0.0.1:1/inexistente")
        .unwrap();
    for admin in [None, Some(nowhere)] {
        let app = TestApp::with(|state| state.admin = admin).await;
        let (_, _, session) = administrator(&app).await;
        let reply = app.get(SESSION).session(&session).await;
        assert_eq!(reply.problem(), (404, "not-found"));
        let reply = enter(&app, &session, PASSWORD).await;
        assert_eq!(reply.problem(), (404, "not-found"));
        assert_eq!(app.get("/v1/me").session(&session).await.status, 200);
    }
}

/// A senha demora a ser conferida. Quem perde o acesso nesse meio-tempo não entra.
#[tokio::test]
async fn perder_o_acesso_enquanto_a_senha_e_conferida() {
    let app = TestApp::new().await;
    let (user, email, session) = administrator(&app).await;
    // A retirada fica pendente: a sessão nova espera por ela no banco.
    let mut gate = app.db.owner.begin().await.unwrap();
    sqlx::query("DELETE FROM platform_admins WHERE user_id = $1")
        .bind(user)
        .execute(&mut *gate)
        .await
        .unwrap();
    let release = async {
        app.db.wait_blocked(&mut gate, 1).await;
        gate.commit().await.unwrap();
    };
    let (reply, ()) = tokio::join!(enter(&app, &session, PASSWORD), release);
    assert_eq!(reply.problem(), (404, "not-found"), "{email}");
    assert_eq!(open_sessions(&app, user).await, 0);
}
