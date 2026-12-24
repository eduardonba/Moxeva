//! Criar uma empresa: endereço, limite por pessoa e a sessão nova que vem junto.
use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{
    MATRIX, TestDb,
    app::{Reply, TestApp},
};

async fn create(app: &TestApp, session: &str, name: &str) -> Reply {
    app.post("/v1/tenants", json!({ "name": name }))
        .session(session)
        .await
}

/// Cria e devolve a sessão nova e o endereço.
async fn created(app: &TestApp, session: &str, name: &str) -> (String, String) {
    let reply = create(app, session, name).await;
    assert_eq!(
        reply.status,
        StatusCode::CREATED,
        "{name}: {:?}",
        reply.body
    );
    let slug = reply.body["slug"].as_str().unwrap().to_owned();
    (reply.session(), slug)
}

/// Empresas em que a pessoa é Dono.
async fn owned(db: &TestDb, user: Uuid) -> i64 {
    let mut tx = db.context(None, Some(user)).await;
    sqlx::query_scalar("SELECT count(*) FROM tenant_memberships WHERE role_key = 'owner'")
        .fetch_one(&mut *tx)
        .await
        .unwrap()
}

/// Identificador e vencimentos das sessões da pessoa.
async fn sessions(db: &TestDb, user: Uuid) -> Vec<(Uuid, String, String)> {
    sqlx::query_as(
        "SELECT id, idle_expires_at::text, absolute_expires_at::text
         FROM user_sessions WHERE user_id = $1",
    )
    .bind(user)
    .fetch_all(&db.app)
    .await
    .unwrap()
}

/// `base-` seguida de 4 letras minúsculas ou números.
fn has_suffix(slug: &str, base: &str) -> bool {
    slug.strip_prefix(base)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|suffix| {
            suffix.len() == 4
                && suffix
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

#[tokio::test]
async fn criar_empresa_torna_a_pessoa_dona() {
    let app = TestApp::new().await;
    let session = app.session_for(app.db.user().await).await;
    let reply = create(&app, &session, "  Ateliê Lume  ").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    let slug = reply.body["slug"].as_str().unwrap();
    assert_eq!(
        reply.body,
        json!({ "slug": slug, "name": "Ateliê Lume", "role": "owner" })
    );

    let opened = app
        .get(&format!("/v1/t/{slug}"))
        .session(&reply.session())
        .await;
    assert_eq!(opened.body["role"], "owner");
    assert_eq!(opened.body["permissions"], json!(MATRIX[0].1));
}

#[tokio::test]
async fn endereco_repetido_ou_reservado_ganha_sufixo() {
    let app = TestApp::new().await;
    // O banco de testes guarda as empresas das execuções anteriores: o nome precisa ser novo.
    let unique = Uuid::now_v7().simple();
    let name = format!("Ateliê {unique}");
    let session = app.session_for(app.db.user().await).await;
    let (session, first) = created(&app, &session, &name).await;
    assert_eq!(first, format!("atelie-{unique}"));
    let (session, second) = created(&app, &session, &name).await;
    assert!(has_suffix(&second, &first), "{second}");
    let (session, reserved) = created(&app, &session, "Admin").await;
    assert!(has_suffix(&reserved, "admin"), "{reserved}");
    let (_, reserved) = created(&app, &session, "Moxeva").await;
    assert!(has_suffix(&reserved, "moxeva"), "{reserved}");
}

#[tokio::test]
async fn nome_sem_letras_latinas_e_aceito() {
    let app = TestApp::new().await;
    let mut session = app.session_for(app.db.user().await).await;
    for (name, base) in [("日本", "empresa"), ("É", "e")] {
        let (next, slug) = created(&app, &session, name).await;
        assert!(has_suffix(&slug, base), "{name}: {slug}");
        session = next;
    }
}

#[tokio::test]
async fn token_antigo_para_de_valer() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let old = app.session_for(user).await;
    let before = sessions(&app.db, user).await;
    let (new, _) = created(&app, &old, "Ateliê Lume").await;

    assert_eq!(
        app.get("/v1/me").session(&old).await.problem(),
        (401, "unauthenticated")
    );
    let me = app.get("/v1/me").session(&new).await;
    assert_eq!(me.status, StatusCode::OK, "{:?}", me.body);
    // É a mesma sessão: nada de prazo novo nem de um dispositivo a mais na lista.
    assert_eq!(sessions(&app.db, user).await, before);
}

#[tokio::test]
async fn sexta_empresa_e_recusada() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    for _ in 0..4 {
        app.db.tenant(user).await;
    }
    // Participar da empresa de outra pessoa não gasta o limite.
    let other = app.db.tenant(app.db.user().await).await;
    app.db.join(&other, user, "admin").await;

    let session = app.session_for(user).await;
    let (session, _) = created(&app, &session, "Quinta").await;
    let reply = create(&app, &session, "Sexta").await;
    assert_eq!(reply.problem(), (409, "tenant-limit"));
    assert_eq!(reply.set_cookie(), None);
    assert_eq!(owned(&app.db, user).await, 5);
}

#[tokio::test]
async fn duas_criacoes_simultaneas_respeitam_o_limite() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    for _ in 0..4 {
        app.db.tenant(user).await;
    }
    let sessions = [app.session_for(user).await, app.session_for(user).await];

    // Segura a linha da pessoa até as duas criações pararem nela, para que corram de verdade.
    let mut gate = app.db.owner.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM users WHERE id = $1 FOR UPDATE")
        .bind(user)
        .execute(&mut *gate)
        .await
        .unwrap();
    let release = async {
        let waiting = "SELECT count(*) FROM pg_stat_activity
                       WHERE wait_event_type = 'Lock' AND query LIKE '%FOR NO KEY UPDATE%'";
        while sqlx::query_scalar::<_, i64>(waiting)
            .fetch_one(&app.db.owner)
            .await
            .unwrap()
            < 2
        {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        gate.commit().await.unwrap();
    };
    let (first, second, ()) = tokio::time::timeout(Duration::from_secs(60), async {
        tokio::join!(
            create(&app, &sessions[0], "Quinta"),
            create(&app, &sessions[1], "Também quinta"),
            release,
        )
    })
    .await
    .expect("as duas criações não esperaram uma pela outra");

    let mut statuses = [first.status, second.status];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);
    assert_eq!(owned(&app.db, user).await, 5);
}

#[tokio::test]
async fn corpo_com_campo_a_mais_e_recusado() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let session = app.session_for(user).await;
    for extra in [
        ("tenant_id", Value::from(Uuid::now_v7().to_string())),
        ("role", "owner".into()),
    ] {
        let mut body = json!({ "name": "Ateliê Lume" });
        body[extra.0] = extra.1;
        let reply = app
            .post("/v1/tenants", body.clone())
            .session(&session)
            .await;
        assert_eq!(reply.problem(), (422, "validation"), "{body}");
    }
    let reply = create(&app, &session, " ").await;
    assert_eq!(reply.field_errors()["name"], "required");
    assert_eq!(owned(&app.db, user).await, 0);
}

#[tokio::test]
async fn criacao_e_auditada() {
    let app = TestApp::new().await;
    let user = app.db.user().await;
    let session = app.session_for(user).await;
    let (_, slug) = created(&app, &session, "Ateliê Lume").await;

    let mut tx = app.db.context(None, Some(user)).await;
    let tenant: Uuid = sqlx::query_scalar("SELECT id FROM tenants WHERE slug = $1")
        .bind(&slug)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(
        app.db.events(tenant).await,
        [("tenant.created".to_owned(), Some(user), Value::Null)]
    );
}
