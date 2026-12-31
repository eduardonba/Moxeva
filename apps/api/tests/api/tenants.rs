//! Abrir e renomear uma empresa: quem pode, o que aparece e o que fica registrado.
use axum::http::{Method, StatusCode};
use serde_json::json;
use uuid::Uuid;

use crate::common::{
    MATRIX, TestDb, TestTenant,
    app::{Reply, TestApp},
};

fn path(tenant: &TestTenant) -> String {
    format!("/v1/t/{}", tenant.slug)
}

async fn open(app: &TestApp, session: &str, tenant: &TestTenant) -> Reply {
    app.get(&path(tenant)).session(session).await
}

async fn rename(app: &TestApp, session: &str, tenant: &TestTenant, name: &str) -> Reply {
    app.call(Method::PATCH, &path(tenant), Some(json!({ "name": name })))
        .session(session)
        .await
}

/// Última empresa aberta e quando a linha da pessoa mudou pela última vez.
async fn last_opened(db: &TestDb, user: Uuid) -> (Option<Uuid>, String) {
    sqlx::query_as("SELECT last_tenant_id, updated_at::text FROM users WHERE id = $1")
        .bind(user)
        .fetch_one(&db.app)
        .await
        .unwrap()
}

/// Muda os vínculos da empresa por fora da API, que ainda não sabe fazer isso.
async fn change_members(db: &TestDb, tenant: &TestTenant, sql: &'static str, user: Uuid) {
    let mut tx = db.as_owner(tenant).await;
    let changed = sqlx::query(sql).bind(user).execute(&mut *tx).await.unwrap();
    assert_eq!(changed.rows_affected(), 1, "{sql}");
    tx.commit().await.unwrap();
}

#[tokio::test]
async fn membro_ve_empresa_funcao_e_permissoes() {
    let app = TestApp::new().await;
    for (role, permissions) in MATRIX {
        let (session, tenant) = app.member(role).await;
        let reply = open(&app, &session, &tenant).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        let expected = json!({
            "slug": tenant.slug,
            "name": "Empresa de teste",
            "role": role,
            "permissions": permissions,
            "logo_updated_at": null,
            "suspension": null,
        });
        assert_eq!(reply.body, expected);
    }
}

#[tokio::test]
async fn quem_nao_participa_recebe_o_mesmo_que_empresa_inexistente() {
    let app = TestApp::new().await;
    let (session, _) = app.member("owner").await;
    let (_, other) = app.member("owner").await;
    let foreign = open(&app, &session, &other).await;
    let missing = app
        .get("/v1/t/empresa-que-nao-existe")
        .session(&session)
        .await;
    assert_eq!(foreign.problem(), (404, "not-found"));
    assert_eq!(foreign.fingerprint(), missing.fingerprint());
}

#[tokio::test]
async fn endereco_estranho_da_404() {
    let app = TestApp::new().await;
    let (session, _) = app.member("owner").await;
    let long = "a".repeat(300);
    for slug in [
        "ATELIE",
        "a%20b",
        "%F0%9F%98%80",
        "%00",
        "%FF",
        "..%2Fme",
        "-abc",
        &long,
    ] {
        let reply = app.get(&format!("/v1/t/{slug}")).session(&session).await;
        assert_eq!(reply.problem(), (404, "not-found"), "{slug}");
    }
}

#[tokio::test]
async fn resposta_nao_tem_identificador_interno() {
    let app = TestApp::new().await;
    let (session, tenant) = app.member("owner").await;
    for reply in [
        open(&app, &session, &tenant).await,
        rename(&app, &session, &tenant, "Nome novo").await,
    ] {
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        assert!(
            !reply.text.contains(&tenant.id.to_string()),
            "{}",
            reply.text
        );
        assert!(!reply.text.contains("tenant_id"), "{}", reply.text);
    }
}

#[tokio::test]
async fn abrir_a_empresa_grava_a_ultima_usada() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let (a, b) = (app.db.tenant(user).await, app.db.tenant(user).await);
    let session = app.session_for(user).await;

    open(&app, &session, &a).await;
    let first = last_opened(&app.db, user).await;
    assert_eq!(first.0, Some(a.id));

    // Abrir de novo a mesma empresa não grava nada.
    open(&app, &session, &a).await;
    assert_eq!(last_opened(&app.db, user).await, first);

    open(&app, &session, &b).await;
    assert_eq!(last_opened(&app.db, user).await.0, Some(b.id));
}

#[tokio::test]
async fn perder_o_vinculo_vale_na_requisicao_seguinte() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let tenant = app.db.tenant(user).await;
    let session = app.session_for(user).await;
    assert_eq!(open(&app, &session, &tenant).await.status, StatusCode::OK);

    let sql = "DELETE FROM tenant_memberships WHERE user_id = $1";
    change_members(&app.db, &tenant, sql, user).await;
    let reply = open(&app, &session, &tenant).await;
    assert_eq!(reply.problem(), (404, "not-found"));
}

#[tokio::test]
async fn mudar_de_funcao_vale_na_requisicao_seguinte() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let tenant = app.db.tenant(app.db.user().await).await;
    app.db.join(&tenant, user, "admin").await;
    let session = app.session_for(user).await;
    let reply = rename(&app, &session, &tenant, "Antes").await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);

    let sql = "UPDATE tenant_memberships SET role_key = 'viewer' WHERE user_id = $1";
    change_members(&app.db, &tenant, sql, user).await;
    let reply = open(&app, &session, &tenant).await;
    assert_eq!(reply.body["role"], "viewer");
    assert_eq!(reply.body["permissions"], json!([]));
    let reply = rename(&app, &session, &tenant, "Depois").await;
    assert_eq!(reply.problem(), (403, "forbidden"));
}

#[tokio::test]
async fn renomear_muda_o_nome_e_nao_o_endereco() {
    let app = TestApp::new().await;
    let (session, tenant) = app.member("admin").await;
    let reply = rename(&app, &session, &tenant, "  Ateliê Lume  ").await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body["name"], "Ateliê Lume");
    assert_eq!(reply.body["slug"], tenant.slug.as_str());

    let reply = open(&app, &session, &tenant).await;
    assert_eq!(reply.body["name"], "Ateliê Lume");
}

#[tokio::test]
async fn nome_invalido_e_recusado() {
    let app = TestApp::new().await;
    let (session, tenant) = app.member("owner").await;
    let (limit, over) = ("é".repeat(80), "é".repeat(81));
    for (name, code) in [
        ("", "required"),
        ("   ", "required"),
        (&*over, "too_long"),
        ("www.x.com", "invalid_characters"),
        ("Loja HTTP://x", "invalid_characters"),
        ("a\u{7}b", "invalid_characters"),
    ] {
        let reply = rename(&app, &session, &tenant, name).await;
        assert_eq!(reply.problem(), (422, "validation"), "{name:?}");
        assert_eq!(reply.field_errors()["name"], code, "{name:?}");
    }
    let reply = rename(&app, &session, &tenant, &limit).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
}

#[tokio::test]
async fn renomear_e_auditado_com_antes_e_depois() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let tenant = app.db.tenant(user).await;
    let session = app.session_for(user).await;
    // O segundo pedido não muda nada: responde igual e não registra nada.
    for _ in 0..2 {
        let reply = rename(&app, &session, &tenant, "Ateliê Lume").await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        assert_eq!(reply.body["name"], "Ateliê Lume");
    }
    let changes = json!({ "name": { "from": "Empresa de teste", "to": "Ateliê Lume" } });
    assert_eq!(
        app.db.events(tenant.id).await,
        [("tenant.updated".to_owned(), Some(user), changes)]
    );
}

#[tokio::test]
async fn funcao_sem_permissao_nao_renomeia() {
    let app = TestApp::new().await;
    for role in ["sales", "viewer"] {
        let (session, tenant) = app.member(role).await;
        for _ in 0..2 {
            let reply = rename(&app, &session, &tenant, "Invadida").await;
            assert_eq!(reply.problem(), (403, "forbidden"), "{role}");
        }
        let reply = open(&app, &session, &tenant).await;
        assert_eq!(reply.body["name"], "Empresa de teste", "{role}");

        // Insistir não enche a trilha da empresa.
        let events = app.db.events(tenant.id).await;
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0].0, "access.denied");
        assert_eq!(events[0].2, json!({ "permission": "tenant.update" }));
    }
}

#[tokio::test]
async fn abas_em_empresas_diferentes_gravam_cada_uma_na_sua() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let (a, b) = (app.db.tenant(user).await, app.db.tenant(user).await);
    let session = app.session_for(user).await;
    let (first, second) = tokio::join!(
        rename(&app, &session, &a, "Empresa A"),
        rename(&app, &session, &b, "Empresa B"),
    );
    assert_eq!(
        (first.status, second.status),
        (StatusCode::OK, StatusCode::OK)
    );
    for (tenant, name) in [(&a, "Empresa A"), (&b, "Empresa B")] {
        assert_eq!(open(&app, &session, tenant).await.body["name"], name);
    }
}
