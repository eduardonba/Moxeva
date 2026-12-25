//! Contatos de um cliente.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    common::{
        TestTenant,
        app::{Reply, TestApp},
    },
    customers::{create, customer, path},
};

fn contact(name: &str) -> Value {
    json!({ "name": name, "role": null, "email": null, "phone": null })
}

struct Scene {
    app: TestApp,
    tenant: TestTenant,
    session: String,
    /// Caminho dos contatos do cliente, a partir de `/customers`.
    contacts: String,
}

impl Scene {
    async fn new() -> Self {
        let app = TestApp::new().await;
        let (tenant, ana) = app.founded().await;
        let created = create(&app, &ana.session, &tenant, customer("Cliente")).await;
        Self {
            contacts: format!("/{}/contacts", created["id"].as_str().unwrap()),
            app,
            tenant,
            session: ana.session,
        }
    }

    async fn call(&self, method: Method, rest: &str, body: Option<Value>) -> Reply {
        self.app
            .call(method, &path(&self.tenant, rest), body)
            .session(&self.session)
            .await
    }

    async fn add(&self, name: &str) -> Reply {
        self.call(Method::POST, &self.contacts, Some(contact(name)))
            .await
    }

    async fn all(&self) -> Value {
        let customer = self.contacts.trim_end_matches("/contacts");
        let reply = self.call(Method::GET, customer, None).await;
        reply.body["contacts"].clone()
    }
}

#[tokio::test]
async fn cria_edita_e_remove_contato() {
    let scene = Scene::new().await;
    let first = scene.add("Zeca").await;
    assert_eq!(first.status, StatusCode::CREATED, "{:?}", first.body);
    let second = scene.add("Ana").await;
    assert_eq!(scene.all().await, json!([first.body, second.body]));

    let one = format!("{}/{}", scene.contacts, first.body["id"].as_str().unwrap());
    let data = json!({
        "name": "Zeca Lima", "role": "Compras", "email": " Zeca@X.example ", "phone": "",
    });
    let saved = scene.call(Method::PUT, &one, Some(data.clone())).await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    let expected = json!({
        "id": first.body["id"], "name": "Zeca Lima", "role": "Compras",
        "email": "zeca@x.example", "phone": null,
    });
    assert_eq!(saved.body, expected);
    // Salvar de novo o mesmo não muda nem registra nada.
    scene.call(Method::PUT, &one, Some(data)).await;

    let removed = scene.call(Method::DELETE, &one, None).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let again = scene.call(Method::DELETE, &one, None).await;
    assert_eq!(again.problem(), (404, "not-found"));
    assert_eq!(scene.all().await, json!([second.body]));

    // Qual contato e quais campos, nunca os valores, e sempre no histórico do cliente.
    let events = scene.app.db.events(scene.tenant.id).await;
    let events: Vec<_> = events
        .iter()
        .skip(1)
        .map(|(action, _, changes)| (action.as_str(), changes.clone()))
        .collect();
    let (first, second) = (&first.body["id"], &second.body["id"]);
    assert_eq!(
        events,
        [
            (
                "customer.contact_added",
                json!({ "contact": first, "fields": ["name"] })
            ),
            (
                "customer.contact_added",
                json!({ "contact": second, "fields": ["name"] })
            ),
            (
                "customer.contact_updated",
                json!({ "contact": first, "fields": ["name", "role", "email"] })
            ),
            ("customer.contact_removed", json!({ "contact": first })),
        ]
    );
    let customer = scene.contacts.split('/').nth(1).unwrap().to_owned();
    let audited = scene.app.db.audited(scene.tenant.id).await;
    assert_eq!(audited, vec![("customer".to_owned(), customer); 5]);
}

#[tokio::test]
async fn contato_invalido_diz_o_campo() {
    let scene = Scene::new().await;
    let data = json!({ "name": " ", "role": "a".repeat(81), "email": "x", "phone": "1" });
    let reply = scene.call(Method::POST, &scene.contacts, Some(data)).await;
    let errors = reply.field_errors();
    for (field, code) in [
        ("name", "required"),
        ("role", "too_long"),
        ("email", "invalid_email"),
        ("phone", "invalid_phone"),
    ] {
        assert_eq!(
            errors.get(field).map(String::as_str),
            Some(code),
            "{errors:?}"
        );
    }

    let added = scene.add("Zeca").await;
    let one = format!("{}/{}", scene.contacts, added.body["id"].as_str().unwrap());
    let reply = scene.call(Method::PUT, &one, Some(contact(" "))).await;
    assert_eq!(reply.field_errors()["name"], "required");
}

#[tokio::test]
async fn contato_de_outro_cliente() {
    let scene = Scene::new().await;
    let added = scene.add("Zeca").await;
    let other = create(&scene.app, &scene.session, &scene.tenant, customer("Outro")).await;
    let crossed = format!(
        "/{}/contacts/{}",
        other["id"].as_str().unwrap(),
        added.body["id"].as_str().unwrap()
    );
    for (method, body) in [
        (Method::PUT, Some(contact("Trocado"))),
        (Method::DELETE, None),
    ] {
        let reply = scene.call(method, &crossed, body).await;
        assert_eq!(reply.problem(), (404, "not-found"));
    }
    assert_eq!(scene.all().await, json!([added.body]));
}

#[tokio::test]
async fn no_maximo_dez_contatos() {
    let scene = Scene::new().await;
    for number in 1..10 {
        let reply = scene.add(&format!("Contato {number}")).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    }
    // O cliente fica preso até os dois estarem esperando, para que corram de verdade.
    let mut gate = scene.app.db.as_owner(&scene.tenant).await;
    sqlx::query("SELECT 1 FROM customers FOR UPDATE")
        .execute(&mut *gate)
        .await
        .unwrap();
    let release = async {
        scene.app.db.wait_blocked(&mut gate, 2).await;
        gate.commit().await.unwrap();
    };
    let (first, second, ()) = tokio::join!(scene.add("Décimo"), scene.add("Outro"), release);
    let mut problems = [first.problem(), second.problem()];
    problems.sort_unstable();
    assert_eq!(problems, [(201, ""), (409, "contact-limit")]);
    assert_eq!(scene.all().await.as_array().unwrap().len(), 10);
}
