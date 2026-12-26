//! Catálogo de produtos e serviços.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    budget_changes::copied,
    budgets::{Desk, content},
    common::{
        TestTenant,
        app::{Reply, TestApp},
    },
};

fn item(name: &str) -> Value {
    json!({
        "kind": "service", "code": null, "name": name, "description": null, "unit": "hora",
        "unit_price": "10.00",
    })
}

fn with(mut data: Value, field: &str, value: impl Into<Value>) -> Value {
    data[field] = value.into();
    data
}

struct Scene {
    app: TestApp,
    tenant: TestTenant,
    session: String,
}

impl Scene {
    async fn new() -> Self {
        let app = TestApp::new().await;
        let (tenant, ana) = app.founded().await;
        Self {
            app,
            tenant,
            session: ana.session,
        }
    }

    async fn call(&self, method: Method, rest: &str, body: Option<Value>) -> Reply {
        let path = format!("/v1/t/{}/catalog{rest}", self.tenant.slug);
        self.app
            .call(method, &path, body)
            .session(&self.session)
            .await
    }

    async fn get(&self, rest: &str) -> Reply {
        self.call(Method::GET, rest, None).await
    }

    async fn create(&self, data: Value) -> Value {
        let reply = self.call(Method::POST, "", Some(data)).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
        reply.body
    }

    async fn save(&self, created: &Value, revision: i32, data: Value) -> Reply {
        let body = json!({ "revision": revision, "item": data });
        self.call(Method::PUT, &one(created), Some(body)).await
    }

    async fn names(&self, query: &str) -> Vec<String> {
        let reply = self.get(query).await;
        reply.body["items"]
            .as_array()
            .unwrap_or_else(|| panic!("{query}: {:?}", reply.body))
            .iter()
            .map(|item| item["name"].as_str().unwrap().to_owned())
            .collect()
    }
}

fn one(created: &Value) -> String {
    format!("/{}", created["id"].as_str().unwrap())
}

#[tokio::test]
async fn cria_e_le_de_volta() {
    let scene = Scene::new().await;
    let sent = json!({
        "kind": "product", "code": " AB-1 ", "name": " Armação  leve ",
        "description": "Titânio\r\nCom estojo", "unit": "un", "unit_price": "1234.5",
    });
    let created = scene.create(sent).await;
    let expected = json!({
        "kind": "product", "code": "AB-1", "name": "Armação leve",
        "description": "Titânio\nCom estojo", "unit": "un", "unit_price": "1234.50",
        "revision": 1, "archived": false,
    });
    for (field, value) in expected.as_object().unwrap() {
        assert_eq!(&created[field], value, "{field}");
    }
    assert_eq!(scene.get(&one(&created)).await.body, created);
    let events = scene.app.db.events(scene.tenant.id).await;
    let (action, _, changes) = &events[0];
    assert_eq!(action, "catalog.created");
    let fields = ["code", "name", "description", "unit", "unit_price"];
    assert_eq!(changes, &json!({ "fields": fields }));
    let audited = scene.app.db.audited(scene.tenant.id).await;
    let id = created["id"].as_str().unwrap().to_owned();
    assert_eq!(audited, [("catalog_item".to_owned(), id)]);
}

#[tokio::test]
async fn preco_volta_como_foi_gravado() {
    let scene = Scene::new().await;
    for (sent, stored) in [
        ("0", "0.00"),
        ("0.10", "0.10"),
        ("999999999999.99", "999999999999.99"),
    ] {
        let created = scene.create(with(item("Item"), "unit_price", sent)).await;
        assert_eq!(created["unit_price"], stored);
        assert_eq!(scene.get(&one(&created)).await.body["unit_price"], stored);
    }
    for invalid in ["", "-1", "1.234", "1,50", "1000000000000"] {
        let data = with(item("Item"), "unit_price", invalid);
        let reply = scene.call(Method::POST, "", Some(data)).await;
        assert_eq!(
            reply.field_errors()["unit_price"],
            "invalid_amount",
            "{invalid}"
        );
    }
    let number = with(item("Item"), "unit_price", 10);
    let reply = scene.call(Method::POST, "", Some(number)).await;
    assert_eq!(reply.problem(), (422, "validation"));
}

#[tokio::test]
async fn campos_invalidos_dizem_qual_e() {
    let scene = Scene::new().await;
    for (field, value, code) in [
        ("name", " ".to_owned(), "required"),
        ("name", "a".repeat(121), "too_long"),
        ("code", "a".repeat(41), "too_long"),
        ("unit", String::new(), "required"),
        ("unit", "a".repeat(13), "too_long"),
        ("description", "a".repeat(501), "too_long"),
    ] {
        let data = with(item("Item"), field, value);
        let reply = scene.call(Method::POST, "", Some(data)).await;
        assert_eq!(reply.field_errors()[field], code, "{field}");
    }

    let created = scene.create(item("Item")).await;
    let data = with(item(&"a".repeat(121)), "unit_price", "1,5");
    let errors = scene.save(&created, 1, data).await.field_errors();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert_eq!(errors["name"], "too_long");
    assert_eq!(errors["unit_price"], "invalid_amount");
}

#[tokio::test]
async fn duas_mudancas_de_preco_ao_mesmo_tempo() {
    let scene = Scene::new().await;
    let created = scene.create(item("Consulta")).await;
    // O item fica preso até as duas estarem esperando, para que corram de verdade.
    let mut gate = scene.app.db.as_owner(&scene.tenant).await;
    sqlx::query("SELECT 1 FROM catalog_items FOR UPDATE")
        .execute(&mut *gate)
        .await
        .unwrap();
    let release = async {
        scene.app.db.wait_blocked(&mut gate, 2).await;
        gate.commit().await.unwrap();
    };
    let price = |value| with(item("Consulta"), "unit_price", value);
    let (first, second, ()) = tokio::join!(
        scene.save(&created, 1, price("11.00")),
        scene.save(&created, 1, price("12.00")),
        release
    );
    let mut problems = [first.problem(), second.problem()];
    problems.sort_unstable();
    assert_eq!(problems, [(200, ""), (409, "stale")]);
}

#[tokio::test]
async fn item_e_auditoria_andam_juntos() {
    let scene = Scene::new().await;
    scene.app.db.break_audit().await;
    let created = scene.create(item("Item")).await;
    let broken = TestApp::with(|state| state.db = crate::common::unaudited_pool()).await;
    let broken = Scene {
        app: broken,
        tenant: TestTenant {
            id: scene.tenant.id,
            slug: scene.tenant.slug.clone(),
        },
        session: scene.session.clone(),
    };
    let update = json!({ "revision": 1, "item": item("Outro") });
    for (method, rest, body) in [
        (Method::POST, String::new(), Some(item("Novo"))),
        (Method::PUT, one(&created), Some(update)),
        (Method::POST, format!("{}/archive", one(&created)), None),
        (Method::DELETE, one(&created), None),
    ] {
        let reply = broken.call(method.clone(), &rest, body).await;
        assert_eq!(reply.problem(), (500, "internal-error"), "{method} {rest}");
    }
    assert_eq!(scene.names("").await, ["Item"]);
    assert_eq!(scene.get(&one(&created)).await.body, created);
}

#[tokio::test]
async fn codigo_repetido_sem_diferenciar_maiusculas() {
    let scene = Scene::new().await;
    let first = scene.create(with(item("Primeiro"), "code", "AB-1")).await;
    let second = scene.create(item("Sem código")).await;
    scene.create(item("Também sem código")).await;
    scene
        .call(Method::POST, &format!("{}/archive", one(&first)), None)
        .await;

    let taken = with(item("Outro"), "code", "ab-1");
    let created = scene.call(Method::POST, "", Some(taken.clone())).await;
    let saved = scene.save(&second, 1, taken).await;
    for reply in [created, saved] {
        assert_eq!(reply.problem(), (409, "duplicate"));
        assert_eq!(reply.field_errors()["code"], "duplicate");
        let existing = json!({ "id": first["id"], "archived": true });
        assert_eq!(reply.body["existing"], existing);
    }
}

#[tokio::test]
async fn busca_filtros_e_paginas() {
    let scene = Scene::new().await;
    let lens = with(item("Lente Ótica"), "code", "LEN.50/A");
    let lens = scene.create(with(lens, "kind", "product")).await;
    scene
        .create(with(item("Conserto"), "description", "troca de lente"))
        .await;
    for (query, expected) in [
        ("", vec!["Conserto", "Lente Ótica"]),
        ("?q=otica", vec!["Lente Ótica"]),
        ("?q=len.50", vec!["Lente Ótica"]),
        ("?q=troca", vec![]),
        ("?kind=product", vec!["Lente Ótica"]),
        ("?kind=service", vec!["Conserto"]),
        ("?archived=true", vec![]),
    ] {
        assert_eq!(scene.names(query).await, expected, "{query}");
    }
    let archive = format!("{}/archive", one(&lens));
    scene.call(Method::POST, &archive, None).await;
    assert_eq!(scene.names("").await, ["Conserto"]);
    assert_eq!(scene.names("?archived=true").await, ["Lente Ótica"]);
    let restore = format!("{}/restore", one(&lens));
    scene.call(Method::POST, &restore, None).await;
    assert_eq!(scene.names("").await.len(), 2);

    for number in 0..24 {
        scene.create(item(&format!("Z{number}"))).await;
    }
    let last = scene.get("?page=99").await;
    assert_eq!(last.body["page"], 2);
    assert_eq!(last.body["total"], 26);
    let reply = scene.get("?kind=person").await;
    assert_eq!(reply.problem(), (422, "validation"));
}

/// Em medidas e códigos, o símbolo no meio dos números muda o que se procura.
#[tokio::test]
async fn busca_nao_ignora_a_pontuacao_de_medidas() {
    let scene = Scene::new().await;
    for name in ["Broca 1/4", "Cabo 14mm"] {
        scene.create(item(name)).await;
    }
    assert_eq!(scene.names("?q=1/4").await, ["Broca 1/4"]);
    assert_eq!(scene.names("?q=14").await, ["Cabo 14mm"]);
}

#[tokio::test]
async fn mudanca_de_preco_fica_na_auditoria() {
    let scene = Scene::new().await;
    let created = scene.create(item("Consulta")).await;
    let data = with(item("Consulta"), "unit_price", "12");
    let saved = scene.save(&created, 1, data.clone()).await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    assert_eq!(saved.body["revision"], 2);
    // Repetir com a revisão nova não muda nada; com a antiga, é recusado.
    let same = scene.save(&created, 2, data.clone()).await;
    assert_eq!(same.body, saved.body);
    let stale = scene.save(&created, 1, data).await;
    assert_eq!(stale.problem(), (409, "stale"));

    let events = scene.app.db.events(scene.tenant.id).await;
    let (action, _, changes) = &events[1];
    assert_eq!(action, "catalog.updated");
    let price = json!({ "from": "10.00", "to": "12.00" });
    assert_eq!(
        changes,
        &json!({ "fields": ["unit_price"], "unit_price": price })
    );
    assert_eq!(events.len(), 2);
}

#[tokio::test]
async fn excluir_item() {
    let scene = Scene::new().await;
    let created = scene.create(item("Item")).await;
    let reply = scene.call(Method::DELETE, &one(&created), None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(
        scene.get(&one(&created)).await.problem(),
        (404, "not-found")
    );
    let reply = scene.save(&created, 1, item("Item")).await;
    assert_eq!(reply.problem(), (404, "not-found"));
}

#[tokio::test]
async fn item_de_outra_empresa_nao_existe() {
    let own = Scene::new().await;
    let other = Scene::new().await;
    let theirs = other.create(item("Alheio")).await;
    let update = json!({ "revision": 1, "item": item("Novo nome") });
    let calls = [
        (Method::GET, one(&theirs), None),
        (Method::PUT, one(&theirs), Some(update)),
        (Method::POST, format!("{}/archive", one(&theirs)), None),
        (Method::POST, format!("{}/restore", one(&theirs)), None),
        (Method::DELETE, one(&theirs), None),
    ];
    for (method, rest, body) in &calls {
        let reply = own.call(method.clone(), rest, body.clone()).await;
        assert_eq!(reply.problem(), (404, "not-found"), "{method} {rest}");
    }
    for (method, rest, body) in &calls {
        let reply = other.call(method.clone(), rest, body.clone()).await;
        assert!(reply.status.is_success(), "{method} {rest}: {reply:?}");
    }
}

#[tokio::test]
async fn vendas_le_mas_nao_muda() {
    let scene = Scene::new().await;
    let created = scene.create(item("Consulta")).await;
    let sales = scene.app.joins(&scene.tenant, "sales").await;
    let sales = Scene {
        session: sales.session,
        ..scene
    };
    assert_eq!(sales.names("").await, ["Consulta"]);
    assert_eq!(sales.get(&one(&created)).await.status, StatusCode::OK);
    let update = json!({ "revision": 1, "item": item("De graça") });
    for (method, rest, body) in [
        (Method::POST, String::new(), Some(item("Novo"))),
        (Method::PUT, one(&created), Some(update)),
        (Method::POST, format!("{}/archive", one(&created)), None),
        (Method::POST, format!("{}/restore", one(&created)), None),
        (Method::DELETE, one(&created), None),
    ] {
        let reply = sales.call(method.clone(), &rest, body).await;
        assert_eq!(reply.problem(), (403, "forbidden"), "{method} {rest}");
    }
    assert_eq!(sales.get(&one(&created)).await.body, created);
}

#[tokio::test]
async fn limite_de_itens() {
    let scene = Scene::new().await;
    let mut tx = scene.app.db.context(Some(scene.tenant.id), None).await;
    sqlx::query(
        "INSERT INTO catalog_items (id, tenant_id, kind, name, unit, unit_price, search_text)
         SELECT gen_random_uuid(), $1, 'product', 'Item', 'un', 1, 'item'
         FROM generate_series(1, 4999)",
    )
    .bind(scene.tenant.id)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    scene.create(item("O último")).await;
    let reply = scene.call(Method::POST, "", Some(item("Um a mais"))).await;
    // Antes de conferir, para o banco de testes não crescer a cada execução.
    let mut tx = scene.app.db.context(Some(scene.tenant.id), None).await;
    sqlx::query("DELETE FROM catalog_items")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(reply.problem(), (409, "catalog-limit"));
}

#[tokio::test]
async fn item_em_orcamento_nao_se_exclui() {
    let desk = Desk::new().await;
    let used = desk.add("/catalog", item("Consulta")).await;
    let typed = desk.add("/catalog", item("Consulta")).await;
    for created in [&used, &typed] {
        assert_eq!(created["in_use"], false);
    }
    let budget = desk.budget("Título").await;
    let mut by_hand = copied(&used, "10.00");
    by_hand["catalog_item_id"] = Value::Null;
    let items = vec![copied(&used, "10.00"), by_hand];
    let budget = desk
        .save(&budget, with(content(&budget), "items", items))
        .await;

    let rest = |record: &Value| format!("/catalog{}", one(record));
    for archived in [false, true] {
        if archived {
            desk.act(&budget, "archive").await;
        }
        let reply = desk.delete(&rest(&used)).await;
        assert_eq!(reply.problem(), (409, "in-use"), "{archived}");
    }
    let archive = format!("{}/archive", rest(&used));
    let reply = desk.call(Method::POST, &archive, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(desk.get(&rest(&used)).await.body["in_use"], true);
    let listed = desk.get("/catalog?archived=true").await;
    assert_eq!(listed.body["items"][0]["in_use"], true);
    // O mesmo nome, digitado à mão no orçamento, não é o item do catálogo.
    assert_eq!(desk.get(&rest(&typed)).await.body["in_use"], false);
    let reply = desk.delete(&rest(&typed)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
}

#[tokio::test]
async fn tirar_o_item_do_orcamento_libera() {
    let desk = Desk::new().await;
    let created = desk.add("/catalog", item("Consulta")).await;
    let budget = desk.budget("Título").await;
    let items = vec![copied(&created, "10.00")];
    let budget = desk
        .save(&budget, with(content(&budget), "items", items))
        .await;
    let empty = with(content(&budget), "items", Vec::<Value>::new());
    desk.save(&budget, empty).await;
    let rest = format!("/catalog{}", one(&created));
    assert_eq!(desk.get(&rest).await.body["in_use"], false);
    let reply = desk.delete(&rest).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
}
