//! Editar, arquivar e excluir clientes.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    budgets::{Desk, hold},
    common::{
        TestTenant,
        app::{Reply, TestApp},
    },
    customers::{CPF, create, customer, path, with},
};

fn id(record: &Value) -> &str {
    record["id"].as_str().unwrap()
}

async fn call(
    app: &TestApp,
    session: &str,
    tenant: &TestTenant,
    (method, rest): (Method, &str),
    body: Option<Value>,
) -> Reply {
    app.call(method, &path(tenant, rest), body)
        .session(session)
        .await
}

async fn save(
    app: &TestApp,
    session: &str,
    tenant: &TestTenant,
    id: &str,
    revision: i32,
    data: Value,
) -> Reply {
    let body = json!({ "revision": revision, "customer": data });
    call(
        app,
        session,
        tenant,
        (Method::PUT, &format!("/{id}")),
        Some(body),
    )
    .await
}

async fn total(app: &TestApp, session: &str, tenant: &TestTenant, query: &str) -> Value {
    let reply = call(app, session, tenant, (Method::GET, query), None).await;
    reply.body["total"].clone()
}

#[tokio::test]
async fn edita_e_sobe_a_revisao() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let created = create(&app, &ana.session, &tenant, customer("Nome antigo")).await;
    let data = with(customer("Nome antigo"), "email", "sigiloso@x.example");
    let data = with(data, "phone", "1234-5678");
    let reply = save(&app, &ana.session, &tenant, id(&created), 1, data.clone()).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body["revision"], 2);
    assert_eq!(reply.body["email"], "sigiloso@x.example");

    let renamed = with(data, "name", "Nome novo");
    let reply = save(&app, &ana.session, &tenant, id(&created), 2, renamed).await;
    assert_eq!(reply.body["revision"], 3);
    assert_eq!(total(&app, &ana.session, &tenant, "?q=novo").await, 1);
    assert_eq!(total(&app, &ana.session, &tenant, "?q=antigo").await, 0);

    // Quais campos, nunca os valores.
    let events = app.db.events(tenant.id).await;
    let updated: Vec<_> = events
        .iter()
        .filter(|(action, ..)| action == "customer.updated")
        .map(|(_, actor, changes)| (*actor, changes.clone()))
        .collect();
    assert_eq!(
        updated,
        [
            (Some(ana.user), json!({ "fields": ["email", "phone"] })),
            (Some(ana.user), json!({ "fields": ["name"] })),
        ]
    );
}

#[tokio::test]
async fn edicao_invalida_diz_os_campos() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let created = create(&app, &ana.session, &tenant, customer("Ana")).await;
    // Um número errado no CPF, que o banco não perceberia.
    let data = with(customer(&"a".repeat(121)), "document", "529.982.247-26");
    let reply = save(&app, &ana.session, &tenant, id(&created), 1, data).await;
    let errors = reply.field_errors();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert_eq!(errors["name"], "too_long");
    assert_eq!(errors["document"], "invalid_document");
}

#[tokio::test]
async fn salvar_sem_mudar_nada() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let created = create(&app, &ana.session, &tenant, customer("Ana")).await;
    let reply = save(
        &app,
        &ana.session,
        &tenant,
        id(&created),
        1,
        customer(" Ana "),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body, created);
    assert_eq!(app.db.events(tenant.id).await.len(), 1);
}

#[tokio::test]
async fn revisao_antiga_e_recusada() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let created = create(&app, &ana.session, &tenant, customer("Ana")).await;
    let id = id(&created);
    save(&app, &ana.session, &tenant, id, 1, customer("Bia")).await;
    for revision in [1, 3] {
        let reply = save(&app, &ana.session, &tenant, id, revision, customer("Caio")).await;
        assert_eq!(reply.problem(), (409, "stale"), "{revision}");
    }
    let current = call(
        &app,
        &ana.session,
        &tenant,
        (Method::GET, &format!("/{id}")),
        None,
    )
    .await;
    assert_eq!(current.body["name"], "Bia");
}

#[tokio::test]
async fn duas_edicoes_ao_mesmo_tempo() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let created = create(&app, &ana.session, &tenant, customer("Ana")).await;
    let id = id(&created);

    // A linha fica presa até as duas estarem esperando, para que corram de verdade.
    let mut gate = app.db.as_owner(&tenant).await;
    sqlx::query("SELECT 1 FROM customers WHERE id = $1::text::uuid FOR UPDATE")
        .bind(id)
        .execute(&mut *gate)
        .await
        .unwrap();
    let release = async {
        app.db.wait_blocked(&mut gate, 2).await;
        gate.commit().await.unwrap();
    };
    let (first, second, ()) = tokio::join!(
        save(&app, &ana.session, &tenant, id, 1, customer("Bia")),
        save(&app, &ana.session, &tenant, id, 1, customer("Caio")),
        release
    );
    let mut statuses = [first.status.as_u16(), second.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409], "{first:?} {second:?}");
}

#[tokio::test]
async fn trocar_para_documento_de_outro_cliente() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let owner = with(customer("Dono do CPF"), "document", CPF);
    let owner = create(&app, &ana.session, &tenant, owner).await;
    let other = create(&app, &ana.session, &tenant, customer("Outro")).await;
    let data = with(customer("Outro"), "document", CPF);
    let reply = save(&app, &ana.session, &tenant, id(&other), 1, data).await;
    assert_eq!(reply.problem(), (409, "duplicate"));
    assert_eq!(reply.body["existing"]["id"], owner["id"]);
}

#[tokio::test]
async fn arquivar_e_desarquivar() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let created = create(&app, &ana.session, &tenant, customer("Ana")).await;
    let id = id(&created);
    for (action, active, archived) in [("archive", 0, 1), ("restore", 1, 0)] {
        for _ in 0..2 {
            let rest = format!("/{id}/{action}");
            let reply = call(&app, &ana.session, &tenant, (Method::POST, &rest), None).await;
            assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
        }
        assert_eq!(total(&app, &ana.session, &tenant, "").await, active);
        let query = "?archived=true";
        assert_eq!(total(&app, &ana.session, &tenant, query).await, archived);
    }
    // Quem estava editando enquanto isso ainda consegue salvar.
    let reply = save(&app, &ana.session, &tenant, id, 1, customer("Bia")).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let actions: Vec<String> = app
        .db
        .events(tenant.id)
        .await
        .into_iter()
        .map(|(action, ..)| action)
        .collect();
    assert_eq!(
        actions,
        [
            "customer.created",
            "customer.archived",
            "customer.restored",
            "customer.updated"
        ]
    );
}

#[tokio::test]
async fn excluir_leva_os_contatos() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let created = create(&app, &ana.session, &tenant, customer("Ana")).await;
    let id = id(&created);
    let contact = json!({ "name": "Contato", "role": null, "email": null, "phone": null });
    let contacts = format!("/{id}/contacts");
    call(
        &app,
        &ana.session,
        &tenant,
        (Method::POST, &contacts),
        Some(contact),
    )
    .await;

    let one = format!("/{id}");
    let reply = call(&app, &ana.session, &tenant, (Method::DELETE, &one), None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    for method in [Method::GET, Method::DELETE] {
        let reply = call(&app, &ana.session, &tenant, (method, &one), None).await;
        assert_eq!(reply.problem(), (404, "not-found"));
    }
    let reply = save(&app, &ana.session, &tenant, id, 1, customer("Bia")).await;
    assert_eq!(reply.problem(), (404, "not-found"));

    let mut tx = app.db.context(Some(tenant.id), None).await;
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM customer_contacts")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// Sem o registro da auditoria, nada muda.
#[tokio::test]
async fn cadastro_e_auditoria_andam_juntos() {
    let app = TestApp::new().await;
    app.db.break_audit().await;
    let broken = TestApp::with(|state| state.db = crate::common::unaudited_pool()).await;
    let (tenant, ana) = app.founded().await;
    let created = create(&app, &ana.session, &tenant, customer("Ana")).await;
    let id = id(&created);
    let update = json!({ "revision": 1, "customer": customer("Bia") });
    for (method, rest, body) in [
        (Method::POST, String::new(), Some(customer("Caio"))),
        (Method::PUT, format!("/{id}"), Some(update)),
        (Method::POST, format!("/{id}/archive"), None),
        (Method::DELETE, format!("/{id}"), None),
        (
            Method::POST,
            format!("/{id}/contacts"),
            Some(json!({ "name": "Zeca", "role": null, "email": null, "phone": null })),
        ),
    ] {
        let reply = call(&broken, &ana.session, &tenant, (method, &rest), body).await;
        assert_eq!(reply.problem(), (500, "internal-error"), "{rest}");
    }
    assert_eq!(total(&app, &ana.session, &tenant, "").await, 1);
    let current = call(
        &app,
        &ana.session,
        &tenant,
        (Method::GET, &format!("/{id}")),
        None,
    )
    .await;
    assert_eq!(current.body, created);
}

/// Só o banco sabe com certeza se há orçamento, então é ele quem recusa. A API traduz.
#[tokio::test]
async fn cliente_com_orcamento_nao_se_exclui() {
    let desk = Desk::new().await;
    let one = format!("/customers/{}", id(&desk.customer));
    let contact = json!({ "name": "Contato", "role": null, "email": null, "phone": null });
    desk.add(&format!("{one}/contacts"), contact).await;
    let before = desk.get(&one).await.body;
    assert_eq!(before["in_use"], false);
    // Um orçamento em outra empresa não conta.
    Desk::new().await.budget("Alheio").await;
    assert_eq!(desk.get(&one).await.body["in_use"], false);

    let budget = desk.budget("Título").await;
    let events = desk.app.db.events(desk.tenant.id).await;
    for archived in [false, true] {
        if archived {
            desk.act(&budget, "archive").await;
        }
        let reply = desk.delete(&one).await;
        assert_eq!(reply.problem(), (409, "in-use"), "{archived}");
    }
    let current = desk.get(&one).await.body;
    assert_eq!(current["in_use"], true);
    assert_eq!(current["contacts"], before["contacts"]);
    // Só o arquivamento do orçamento foi registrado.
    let now = desk.app.db.events(desk.tenant.id).await;
    assert_eq!(now.len(), events.len() + 1, "{now:?}");

    let archive = format!("{one}/archive");
    let reply = desk.call(Method::POST, &archive, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    desk.delete(&format!("/budgets/{}", id(&budget))).await;
    assert_eq!(desk.get(&one).await.body["in_use"], false);
    let reply = desk.delete(&one).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
}

#[tokio::test]
async fn excluir_cliente_enquanto_nasce_o_orcamento() {
    let desk = Desk::new().await;
    let mut birth = desk.app.db.context(Some(desk.tenant.id), None).await;
    let insert = "INSERT INTO budgets (id, tenant_id, number, customer_id, title, search_text)
                  SELECT gen_random_uuid(), tenant_id, 1, id, 'Título', 'titulo'
                  FROM customers WHERE id = $1";
    hold(&mut birth, insert, &desk.customer).await;
    let one = format!("/customers/{}", id(&desk.customer));
    let release = async {
        desk.app.db.wait_blocked(&mut birth, 1).await;
        birth.commit().await.unwrap();
    };
    let (reply, ()) = tokio::join!(desk.delete(&one), release);
    assert_eq!(reply.problem(), (409, "in-use"), "{:?}", reply.body);
}
