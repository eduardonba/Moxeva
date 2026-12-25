//! Cadastro, busca e leitura de clientes.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{
    TestTenant,
    app::{Reply, TestApp},
};

pub const CPF: &str = "52998224725";
pub const CNPJ: &str = "12ABC34501DE35";

/// Cliente só com nome. Os testes mudam o que precisam.
pub fn customer(name: &str) -> Value {
    json!({
        "kind": "person", "name": name, "document": null, "email": null, "phone": null,
        "address": null, "notes": null,
    })
}

/// O mesmo cliente com este campo trocado.
pub fn with(mut data: Value, field: &str, value: impl Into<Value>) -> Value {
    data[field] = value.into();
    data
}

pub fn path(tenant: &TestTenant, rest: &str) -> String {
    format!("/v1/t/{}/customers{rest}", tenant.slug)
}

/// Cadastra pela API e devolve o cliente criado.
pub async fn create(app: &TestApp, session: &str, tenant: &TestTenant, data: Value) -> Value {
    let reply = app.post(&path(tenant, ""), data).session(session).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    reply.body
}

async fn list(app: &TestApp, session: &str, tenant: &TestTenant, query: &str) -> Reply {
    app.get(&path(tenant, query)).session(session).await
}

fn names(reply: &Reply) -> Vec<&str> {
    reply.body["items"]
        .as_array()
        .unwrap_or_else(|| panic!("{:?}", reply.body))
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn cria_e_le_de_volta() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let address = json!({
        "postal_code": "01310-100", "street": " Av. Paulista ", "number": "1000",
        "complement": "", "district": "Bela Vista", "city": "São Paulo", "state": "sp",
    });
    let sent = json!({
        "kind": "company", "name": "  Ótica   Central ", "document": "12.abc.345/01de-35",
        "email": " Contato@Otica.Example ", "phone": "(11) 3333-4444 ramal 21",
        "address": address, "notes": "Primeira linha\r\nSegunda linha",
    });
    let created = create(&app, &ana.session, &tenant, sent).await;
    let expected = json!({
        "kind": "company", "name": "Ótica Central", "document": CNPJ,
        "email": "contato@otica.example", "phone": "(11) 3333-4444 ramal 21",
        "address": {
            "postal_code": "01310100", "street": "Av. Paulista", "number": "1000",
            "complement": null, "district": "Bela Vista", "city": "São Paulo", "state": "SP",
        },
        "notes": "Primeira linha\nSegunda linha",
        "revision": 1, "archived": false, "contacts": [],
    });
    for (field, value) in expected.as_object().unwrap() {
        assert_eq!(&created[field], value, "{field}");
    }
    let id: Uuid = created["id"].as_str().unwrap().parse().unwrap();
    let reply = list(&app, &ana.session, &tenant, &format!("/{id}")).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body, created);
    assert!(!reply.text.contains(&tenant.id.to_string()));

    let events = app.db.events(tenant.id).await;
    let fields = json!(["name", "document", "email", "phone", "address", "notes"]);
    assert_eq!(
        events,
        [(
            "customer.created".to_owned(),
            Some(ana.user),
            json!({ "fields": fields })
        )]
    );
}

#[tokio::test]
async fn so_o_nome_e_obrigatorio() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    create(&app, &ana.session, &tenant, customer("Bia")).await;

    // Vazio é o mesmo que nada. Um endereço todo em branco também.
    let blank = json!({
        "postal_code": "", "street": " ", "number": "", "complement": "", "district": "",
        "city": "", "state": "",
    });
    let mut data = with(customer("Caio"), "address", blank);
    for field in ["document", "email", "phone", "notes"] {
        data[field] = json!("  ");
    }
    let created = create(&app, &ana.session, &tenant, data).await;
    for field in ["document", "email", "phone", "address", "notes"] {
        assert_eq!(created[field], Value::Null, "{field}");
    }

    let reply = app
        .post(&path(&tenant, ""), customer(" \u{200B} "))
        .session(&ana.session)
        .await;
    assert_eq!(reply.field_errors()["name"], "required");

    // Um campo esquecido é recusado: num `PUT`, aceitá-lo apagaria o que estava gravado.
    let mut missing = customer("Dora");
    missing.as_object_mut().unwrap().remove("phone");
    let reply = app
        .post(&path(&tenant, ""), missing)
        .session(&ana.session)
        .await;
    assert_eq!(reply.problem(), (422, "validation"));
}

#[tokio::test]
async fn campos_invalidos_dizem_qual_e() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let long = "a".repeat(121);
    let address = |field: &str, value: &str| {
        let empty = json!({
            "postal_code": null, "street": null, "number": null, "complement": null,
            "district": null, "city": null, "state": null,
        });
        with(customer("Ana"), "address", with(empty, field, value))
    };
    let ana_with = |field: &str, value: &str| with(customer("Ana"), field, value);
    for (data, field, code) in [
        (ana_with("name", &long), "name", "too_long"),
        (ana_with("name", "a\u{0}b"), "name", "invalid_characters"),
        (
            ana_with("document", "529.982.247-26"),
            "document",
            "invalid_document",
        ),
        (ana_with("document", "---"), "document", "invalid_document"),
        (
            ana_with("document", "12.ABC.345/01DE-35"),
            "document",
            "wrong_kind",
        ),
        (ana_with("email", "ana"), "email", "invalid_email"),
        (ana_with("phone", "1234-567"), "phone", "invalid_phone"),
        (ana_with("phone", &"9".repeat(31)), "phone", "invalid_phone"),
        (ana_with("notes", &"a".repeat(2001)), "notes", "too_long"),
        (
            address("postal_code", "0131010"),
            "postal_code",
            "invalid_postal_code",
        ),
        (address("state", "XX"), "state", "invalid_state"),
        (address("street", &long), "street", "too_long"),
    ] {
        let reply = app
            .post(&path(&tenant, ""), data)
            .session(&ana.session)
            .await;
        assert_eq!(reply.problem(), (422, "validation"), "{field} {code}");
        let errors = reply.field_errors();
        assert_eq!(
            errors.get(field).map(String::as_str),
            Some(code),
            "{errors:?}"
        );
        assert_eq!(errors.len(), 1, "{errors:?}");
    }
    let company = with(ana_with("document", CPF), "kind", "company");
    let reply = app
        .post(&path(&tenant, ""), company)
        .session(&ana.session)
        .await;
    assert_eq!(reply.field_errors()["document"], "wrong_kind");
    assert_eq!(list(&app, &ana.session, &tenant, "").await.body["total"], 0);
}

#[tokio::test]
async fn documento_repetido_aponta_para_o_cadastro() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let other = app.db.tenant(ana.user).await;
    let data = with(customer("Ana"), "document", CPF);
    let first = create(&app, &ana.session, &tenant, data.clone()).await;
    create(&app, &ana.session, &other, data.clone()).await;

    for archived in [false, true] {
        if archived {
            let archive = format!("/{}/archive", first["id"].as_str().unwrap());
            let reply = app
                .call(Method::POST, &path(&tenant, &archive), None)
                .session(&ana.session)
                .await;
            assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
        }
        let reply = app
            .post(&path(&tenant, ""), data.clone())
            .session(&ana.session)
            .await;
        assert_eq!(reply.problem(), (409, "duplicate"));
        assert_eq!(reply.field_errors()["document"], "duplicate");
        let existing = json!({ "id": first["id"], "archived": archived });
        assert_eq!(reply.body["existing"], existing);
    }
}

#[tokio::test]
async fn dois_cadastros_ao_mesmo_tempo_com_o_mesmo_documento() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let data = with(customer("Ana"), "document", CPF);
    let send = || {
        app.post(&path(&tenant, ""), data.clone())
            .session(&ana.session)
            .into_future()
    };
    let (first, second) = tokio::join!(send(), send());
    let mut statuses = [first.status.as_u16(), second.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [201, 409], "{first:?} {second:?}");
}

#[tokio::test]
async fn busca_por_nome_documento_email_e_telefone() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let joao = json!({
        "kind": "person", "name": "João D'Ávila", "document": CPF,
        "email": "joao@casa.example", "phone": "+55 (11) 98765-4321", "address": null,
        "notes": "só para a equipe",
    });
    create(&app, &ana.session, &tenant, joao).await;
    for name in ["Desconto 50%", "a_b", "Maria"] {
        create(&app, &ana.session, &tenant, customer(name)).await;
    }
    let company = with(customer("Ótica"), "kind", "company");
    create(&app, &ana.session, &tenant, with(company, "document", CNPJ)).await;

    let joao = "João D'Ávila";
    for (q, expected) in [
        ("joao", vec![joao]),
        ("JO%C3%83O%20d'avila", vec![joao]),
        (
            "%20%20",
            vec!["a_b", "Desconto 50%", joao, "Maria", "Ótica"],
        ),
        ("529.982", vec![joao]),
        ("529982247", vec![joao]),
        ("98765-43", vec![joao]),
        ("(11)%209", vec![joao]),
        ("@casa", vec![joao]),
        ("12.abc.345/01", vec!["Ótica"]),
        ("50%25", vec!["Desconto 50%"]),
        ("%25", vec!["Desconto 50%"]),
        ("_", vec!["a_b"]),
        ("%5C", vec![]),
        ("%00", vec!["a_b", "Desconto 50%", joao, "Maria", "Ótica"]),
        ("equipe", vec![]),
        ("inexistente", vec![]),
    ] {
        let reply = list(&app, &ana.session, &tenant, &format!("?q={q}")).await;
        assert_eq!(names(&reply), expected, "{q}");
        assert_eq!(reply.body["total"], expected.len(), "{q}");
    }
}

#[tokio::test]
async fn filtros_e_paginas() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    app.db.fill_customers(&tenant, 24).await;
    let company = with(customer("Água"), "kind", "company");
    create(&app, &ana.session, &tenant, company).await;
    create(&app, &ana.session, &tenant, customer("zelia")).await;

    let first = list(&app, &ana.session, &tenant, "").await;
    assert_eq!(first.body["total"], 26);
    assert_eq!(names(&first).len(), 25);
    assert_eq!(names(&first)[0], "Água");
    for page in [2, 99] {
        let reply = list(&app, &ana.session, &tenant, &format!("?page={page}")).await;
        assert_eq!(reply.body["page"], 2);
        assert_eq!(names(&reply), ["zelia"]);
    }
    let companies = list(&app, &ana.session, &tenant, "?kind=company").await;
    assert_eq!(names(&companies), ["Água"]);

    let id = companies.body["items"][0]["id"].as_str().unwrap();
    app.call(
        Method::POST,
        &path(&tenant, &format!("/{id}/archive")),
        None,
    )
    .session(&ana.session)
    .await;
    let archived = list(&app, &ana.session, &tenant, "?archived=true").await;
    assert_eq!(names(&archived), ["Água"]);
    assert_eq!(archived.body["items"][0]["archived"], true);
    assert_eq!(
        list(&app, &ana.session, &tenant, "").await.body["total"],
        25
    );

    let long = format!("?q={}", "a".repeat(121));
    for query in ["?kind=x", "?archived=talvez", "?page=0", &long] {
        let reply = list(&app, &ana.session, &tenant, query).await;
        assert_eq!(reply.problem(), (422, "validation"), "{query}");
    }
}

/// Um cliente que existe, mas em outra empresa da mesma pessoa, é igual a um que não existe.
#[tokio::test]
async fn cliente_de_outra_empresa_nao_existe() {
    let app = TestApp::new().await;
    let (own, ana) = app.founded().await;
    let other = app.db.tenant(ana.user).await;
    let theirs = create(&app, &ana.session, &other, customer("Alheio")).await;
    let id = theirs["id"].as_str().unwrap();
    let contact = json!({ "name": "Contato", "role": null, "email": null, "phone": null });
    let contacts = path(&other, &format!("/{id}/contacts"));
    let created = app
        .post(&contacts, contact.clone())
        .session(&ana.session)
        .await;
    let contact_id = created.body["id"].as_str().unwrap_or_default().to_owned();
    let update = json!({ "revision": 1, "customer": customer("Novo nome") });

    // Na ordem em que dá para fazer tudo com o mesmo cliente. Excluir fica por último.
    let calls = [
        (Method::GET, format!("/{id}"), None),
        (Method::PUT, format!("/{id}"), Some(update)),
        (Method::POST, format!("/{id}/archive"), None),
        (Method::POST, format!("/{id}/restore"), None),
        (
            Method::POST,
            format!("/{id}/contacts"),
            Some(contact.clone()),
        ),
        (
            Method::PUT,
            format!("/{id}/contacts/{contact_id}"),
            Some(contact),
        ),
        (Method::DELETE, format!("/{id}/contacts/{contact_id}"), None),
        (Method::DELETE, format!("/{id}"), None),
    ];
    // Primeiro pela empresa errada: nada pode ter mudado quando a certa pedir.
    for (method, rest, body) in &calls {
        let reply = app
            .call(method.clone(), &path(&own, rest), body.clone())
            .session(&ana.session)
            .await;
        assert_eq!(reply.problem(), (404, "not-found"), "{method} {rest}");
    }
    for (method, rest, body) in &calls {
        let reply = app
            .call(method.clone(), &path(&other, rest), body.clone())
            .session(&ana.session)
            .await;
        assert!(reply.status.is_success(), "{method} {rest}: {reply:?}");
    }
}

#[tokio::test]
async fn identificador_malformado_nao_existe() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let reply = list(&app, &ana.session, &tenant, "/abc").await;
    assert_eq!(reply.problem(), (404, "not-found"));
}

#[tokio::test]
async fn limite_de_clientes() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    app.db.fill_customers(&tenant, 9_999).await;
    create(&app, &ana.session, &tenant, customer("O último")).await;
    let reply = app
        .post(&path(&tenant, ""), customer("Um a mais"))
        .session(&ana.session)
        .await;
    // Antes de conferir, para o banco de testes não guardar 10 mil linhas por execução.
    let mut tx = app.db.context(Some(tenant.id), None).await;
    sqlx::query("DELETE FROM customers")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(reply.problem(), (409, "customer-limit"));
}
