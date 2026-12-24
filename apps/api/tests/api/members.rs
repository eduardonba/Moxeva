//! Lista de membros: quem aparece, em que ordem e o que cada um pode fazer com quem.
use axum::http::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{
    TestTenant,
    app::{Reply, TestApp},
};

async fn list(app: &TestApp, session: &str, tenant: &TestTenant, query: &str) -> Reply {
    app.get(&format!("/v1/t/{}/members{query}", tenant.slug))
        .session(session)
        .await
}

/// Um campo de cada membro, na ordem da lista.
fn each<'a>(reply: &'a Reply, field: &str) -> Vec<&'a Value> {
    reply.body["items"]
        .as_array()
        .unwrap_or_else(|| panic!("{:?}", reply.body))
        .iter()
        .map(|member| &member[field])
        .collect()
}

#[tokio::test]
async fn lista_so_os_membros_da_empresa() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let other = app.db.tenant(ana.user).await;
    app.joins(&other, "viewer").await;

    let reply = list(&app, &ana.session, &tenant, "").await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body["total"], 1);
    assert_eq!(each(&reply, "id"), [&json!(ana.member)]);
    assert_eq!(each(&reply, "email"), [&json!(ana.email)]);
    assert_eq!(each(&reply, "role"), ["owner"]);
    assert_eq!(each(&reply, "is_self"), [true]);
    assert_eq!(each(&reply, "manageable"), [false]);

    let reply = list(&app, &ana.session, &other, "").await;
    assert_eq!(reply.body["total"], 2);
}

#[tokio::test]
async fn lista_em_ordem_alfabetica_do_portugues() {
    let app = TestApp::new().await;
    let (zeca, _) = app.db.person("Zeca").await;
    let tenant = app.db.tenant(zeca).await;
    for name in ["Ótavio", "ana"] {
        let (user, _) = app.db.person(name).await;
        app.db.join(&tenant, user, "viewer").await;
    }
    let reply = list(&app, &app.session_for(zeca).await, &tenant, "").await;
    assert_eq!(each(&reply, "name"), ["ana", "Ótavio", "Zeca"]);
}

#[tokio::test]
async fn funcoes_que_cada_um_pode_dar() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    for role in ["owner", "admin", "sales", "viewer"] {
        app.joins(&tenant, role).await;
    }
    for (person, assignable) in [
        (&owner, json!(["owner", "admin", "sales", "viewer"])),
        (&admin, json!(["admin", "sales", "viewer"])),
    ] {
        let reply = list(&app, &person.session, &tenant, "").await;
        assert_eq!(reply.body["assignable_roles"], assignable);
        for member in reply.body["items"].as_array().unwrap() {
            let is_self = member["id"] == json!(person.member);
            let allowed = assignable.as_array().unwrap().contains(&member["role"]);
            assert_eq!(member["is_self"], is_self, "{member}");
            assert_eq!(member["manageable"], allowed && !is_self, "{member}");
        }
    }
}

#[tokio::test]
async fn paginas_de_25() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    for _ in 0..25 {
        app.db.join(&tenant, app.db.user().await, "viewer").await;
    }
    let mut seen: Vec<Uuid> = Vec::new();
    for (query, page, size) in [
        ("", 1, 25),
        ("?page=2", 2, 1),
        ("?page=99", 2, 1),
        ("?page=9223372036854775807", 2, 1),
    ] {
        let reply = list(&app, &owner.session, &tenant, query).await;
        assert_eq!(reply.body["page"], page, "{query}: {:?}", reply.body);
        assert_eq!(reply.body["page_size"], 25, "{query}");
        assert_eq!(reply.body["total"], 26, "{query}");
        let ids = each(&reply, "id");
        assert_eq!(ids.len(), size, "{query}");
        if seen.len() < 26 {
            seen.extend(
                ids.iter()
                    .map(|id| id.as_str().unwrap().parse::<Uuid>().unwrap()),
            );
        }
    }
    // Quase todos têm o mesmo nome, e mesmo assim ninguém se repete nem falta.
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 26);

    for query in ["?page=0", "?page=-1", "?page=abc", "?page="] {
        let reply = list(&app, &owner.session, &tenant, query).await;
        assert_eq!(reply.problem(), (422, "validation"), "{query}");
    }
}

#[tokio::test]
async fn resposta_nao_tem_identificador_interno() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let reply = list(&app, &owner.session, &tenant, "").await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    for internal in [tenant.id, owner.user] {
        assert!(
            !reply.text.contains(&internal.to_string()),
            "{}",
            reply.text
        );
    }
    assert!(!reply.text.contains("_id\""), "{}", reply.text);
}
