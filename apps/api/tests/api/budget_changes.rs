//! Editar, duplicar, arquivar e excluir orçamentos.
use std::time::Duration;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    budget_preview::{figures, off},
    budgets::{Desk, UNKNOWN, content, hold, id, numbers, three_items},
    common::app::TestApp,
    customers::{customer, with},
};

fn catalog_data(price: &str) -> Value {
    json!({
        "kind": "service", "code": null, "name": "Consulta", "description": "Uma hora",
        "unit": "hora", "unit_price": price,
    })
}

/// Item de orçamento copiado do catálogo.
pub fn copied(catalog_item: &Value, price: &str) -> Value {
    json!({
        "catalog_item_id": catalog_item["id"], "name": "Consulta", "description": "Uma hora",
        "unit": "hora", "quantity": "1", "unit_price": price, "discount": null,
    })
}

/// O item com os números da prévia e o resto preenchido.
fn named(figures: &Value) -> Value {
    let mut item = json!({
        "catalog_item_id": null, "name": "Item", "description": null, "unit": "un",
    });
    for (field, value) in figures.as_object().unwrap() {
        item[field] = value.clone();
    }
    item
}

/// Os três itens dos exemplos e 7,5% de desconto geral: total de 74,03.
fn priced(budget: &Value) -> Value {
    let data = with(content(budget), "items", three_items());
    with(data, "discount", off("percent", "7.5"))
}

impl Desk {
    pub async fn catalog(&self, price: &str) -> Value {
        self.add("/catalog", catalog_data(price)).await
    }

    async fn priced(&self) -> Value {
        let created = self.budget("Reforma").await;
        self.save(&created, priced(&created)).await
    }
}

#[tokio::test]
async fn salva_itens_na_ordem() {
    let desk = Desk::new().await;
    let created = desk.budget("Reforma").await;
    let data = with(priced(&created), "notes", "Primeira\r\nSegunda");
    let data = with(data, "valid_until", "2027-01-31");
    let saved = desk.save(&created, data).await;
    let mut items = three_items();
    items[0]["discount"]["value"] = json!("10.00");
    for (item, total) in items
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(["45.00", "34.90", "0.13"])
    {
        item["total"] = json!(total);
    }
    let expected = json!({
        "items": items, "discount": off("percent", "7.50"), "notes": "Primeira\nSegunda",
        "valid_until": "2027-01-31", "subtotal": "80.03", "discount_total": "6.00",
        "total": "74.03", "revision": 2,
    });
    for (field, value) in expected.as_object().unwrap() {
        assert_eq!(&saved[field], value, "{field}");
    }
    assert_eq!(desk.read(&created).await, saved);
    let summary = desk.get("/budgets").await.body["items"][0].clone();
    assert_eq!(summary["total"], "74.03");
    assert_eq!(summary["valid_until"], "2027-01-31");

    let mut reversed = content(&saved);
    reversed["items"].as_array_mut().unwrap().reverse();
    let saved = desk.save(&saved, reversed).await;
    assert_eq!(saved["items"][0]["name"], "Parafuso");
    assert_eq!(saved["items"][2]["name"], "Instalação");
}

/// Os exemplos do cálculo que valem: a prévia, o salvamento e a leitura dizem o mesmo.
#[tokio::test]
async fn previa_e_gravado_sao_iguais() {
    let desk = Desk::new().await;
    let mut budget = desk.budget("Contas").await;
    let max = "999999999999.99";
    let none = Value::Null;
    let three = || {
        vec![
            figures("1.5", "33.33", off("percent", "10")),
            figures("2", "19.90", off("amount", "4.90")),
            figures("0.5", "0.25", Value::Null),
        ]
    };
    for (items, discount) in [
        (vec![], none.clone()),
        (vec![figures("1.5", "33.33", none.clone())], none.clone()),
        (vec![figures("0.5", "0.25", none.clone())], none.clone()),
        (
            vec![figures("1", "0.05", off("percent", "10"))],
            none.clone(),
        ),
        (vec![figures("0.5", "0.01", none.clone())], none.clone()),
        (vec![figures("0.001", "0.01", none.clone())], none.clone()),
        (vec![figures("0.333", "10.00", none.clone())], none.clone()),
        (
            vec![figures("1", "99.99", off("percent", "33.33"))],
            none.clone(),
        ),
        (
            vec![figures("3", "19.90", off("percent", "100"))],
            none.clone(),
        ),
        (
            vec![figures("2", "10.00", off("amount", "20.00"))],
            none.clone(),
        ),
        (vec![figures("5", "0.00", none.clone())], none.clone()),
        (vec![figures("1", max, none.clone())], none.clone()),
        (three(), none.clone()),
        (three(), off("percent", "7.5")),
        (three(), off("percent", "12.5")),
        (three(), off("percent", "100")),
        (three(), off("amount", "80.03")),
        (
            vec![figures("1", "80.20", none.clone())],
            off("percent", "2.5"),
        ),
        (vec![figures("0.5", "0.25", none.clone()); 3], none.clone()),
        (vec![figures("1", "0.01", none.clone()); 200], none.clone()),
        (
            vec![figures("1", "4999999999.99", none.clone()); 200],
            none.clone(),
        ),
    ] {
        let sent = json!({ "items": items, "discount": discount });
        let preview = desk.post("/budgets/preview", sent.clone()).await;
        assert_eq!(preview.status, StatusCode::OK, "{sent}");
        let data = with(content(&budget), "discount", discount);
        let data = with(data, "items", items.iter().map(named).collect::<Vec<_>>());
        let saved = desk.save(&budget, data).await;
        let read = desk.read(&budget).await;
        for found in [&saved, &read] {
            let lines: Vec<&Value> = found["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| &item["total"])
                .collect();
            let totals = json!({
                "lines": lines, "subtotal": found["subtotal"],
                "discount_total": found["discount_total"], "total": found["total"],
            });
            assert_eq!(totals, preview.body, "{sent}");
        }
        budget = saved;
    }
}

#[tokio::test]
async fn o_que_a_previa_recusa_o_salvamento_tambem() {
    let desk = Desk::new().await;
    let budget = desk.priced().await;
    let max = "999999999999.99";
    let none = Value::Null;
    for (items, discount) in [
        (
            vec![figures("2", "10.00", off("amount", "20.01"))],
            none.clone(),
        ),
        (vec![figures("1.001", max, none.clone())], none.clone()),
        (
            vec![figures("2", "500000000000", off("percent", "50"))],
            none.clone(),
        ),
        (
            vec![figures("999999999.999", max, none.clone())],
            none.clone(),
        ),
        (
            vec![figures("1", "80.03", none.clone())],
            off("amount", "80.04"),
        ),
        (
            vec![figures("1", "5000000000", none.clone()); 200],
            none.clone(),
        ),
        (
            vec![figures("1", "600000000000", none.clone()); 2],
            off("percent", "50"),
        ),
        (vec![figures("3", "33.335", none.clone())], none.clone()),
        (vec![figures("1", "1", none.clone()); 201], none.clone()),
    ] {
        let sent = json!({ "items": items, "discount": discount });
        let preview = desk.post("/budgets/preview", sent).await;
        let data = with(content(&budget), "discount", discount);
        let data = with(data, "items", items.iter().map(named).collect::<Vec<_>>());
        let refused = desk.put(&budget, data).await;
        assert_eq!(refused.problem(), (422, "validation"));
        assert_eq!(refused.field_errors(), preview.field_errors());
        assert!(!refused.field_errors().is_empty());
    }
    assert_eq!(desk.read(&budget).await, budget);
}

#[tokio::test]
async fn campos_invalidos_dizem_qual_e() {
    let desk = Desk::new().await;
    let budget = desk.budget("Título").await;
    let long = |count: usize| json!("a".repeat(count));
    let in_item = |field: &str, value: Value| {
        let mut data = with(content(&budget), "items", three_items());
        data["items"][1][field] = value;
        data
    };
    let edited = |field: &str, value: Value| with(content(&budget), field, value);
    for (data, field, code) in [
        (edited("title", json!(" ")), "title", "required"),
        (edited("notes", long(2001)), "notes", "too_long"),
        (
            edited("valid_until", json!("2027-02-29")),
            "valid_until",
            "invalid_date",
        ),
        (
            edited("valid_until", json!("31/01/2027")),
            "valid_until",
            "invalid_date",
        ),
        (
            edited("customer_id", json!(UNKNOWN)),
            "customer_id",
            "unknown",
        ),
        (in_item("name", json!("")), "items.1.name", "required"),
        (
            in_item("description", long(501)),
            "items.1.description",
            "too_long",
        ),
        (in_item("unit", long(13)), "items.1.unit", "too_long"),
    ] {
        let reply = desk.put(&budget, data).await;
        assert_eq!(reply.problem(), (422, "validation"), "{field} {code}");
        let errors = reply.field_errors();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(
            errors.get(field).map(String::as_str),
            Some(code),
            "{errors:?}"
        );
    }
    // A validade de um orçamento reaberto meses depois já passou, e ele precisa poder ser salvo.
    let past = desk
        .save(&budget, edited("valid_until", json!("2020-01-01")))
        .await;
    assert_eq!(past["valid_until"], "2020-01-01");
}

#[tokio::test]
async fn campo_esquecido_e_recusado() {
    let desk = Desk::new().await;
    let budget = desk.budget("Título").await;
    let full = with(content(&budget), "items", three_items());
    for field in ["discount", "valid_until", "notes"] {
        let mut data = full.clone();
        data.as_object_mut().unwrap().remove(field);
        let reply = desk.put(&budget, data).await;
        assert_eq!(reply.problem(), (422, "validation"), "{field}");
    }
    for field in ["catalog_item_id", "discount", "description"] {
        let mut data = full.clone();
        data["items"][0].as_object_mut().unwrap().remove(field);
        let reply = desk.put(&budget, data).await;
        assert_eq!(reply.problem(), (422, "validation"), "items.{field}");
    }
}

#[tokio::test]
async fn mudar_o_catalogo_nao_muda_o_orcamento() {
    let desk = Desk::new().await;
    let item = desk.catalog("10.00").await;
    let budget = desk.budget("Título").await;
    let data = with(content(&budget), "items", vec![copied(&item, "10.00")]);
    let saved = desk.save(&budget, data).await;

    let changed = with(catalog_data("99.00"), "name", "Outro nome");
    let changed = json!({ "revision": 1, "item": with(changed, "unit", "dia") });
    let one = format!("/catalog/{}", id(&item));
    let reply = desk.call(Method::PUT, &one, Some(changed)).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    desk.call(Method::POST, &format!("{one}/archive"), None)
        .await;

    assert_eq!(desk.read(&budget).await, saved);
    let renamed = desk
        .save(&saved, with(content(&saved), "title", "Outro título"))
        .await;
    assert_eq!(renamed["items"], saved["items"]);
}

#[tokio::test]
async fn vendas_muda_o_preco_so_no_orcamento() {
    let desk = Desk::new().await;
    let item = desk.catalog("10.00").await;
    let budget = desk.budget("Título").await;
    let sales = desk.app.joins(&desk.tenant, "sales").await;
    let data = with(content(&budget), "items", vec![copied(&item, "8.00")]);
    let body = json!({ "revision": 1, "budget": data });
    let rest = format!("/budgets/{}", id(&budget));
    let reply = desk
        .call_as(&sales.session, Method::PUT, &rest, Some(body))
        .await;
    assert_eq!(reply.body["total"], "8.00", "{:?}", reply.body);
    let catalog = desk.get(&format!("/catalog/{}", id(&item))).await;
    assert_eq!(catalog.body["unit_price"], "10.00");
}

#[tokio::test]
async fn item_de_outra_empresa() {
    let (desk, other) = (Desk::new().await, Desk::new().await);
    let theirs = other.catalog("10.00").await;
    let budget = desk.budget("Título").await;
    let send = |catalog_item: Value| {
        let items = vec![copied(&catalog_item, "10.00")];
        desk.put(&budget, with(content(&budget), "items", items))
    };
    let foreign = send(theirs).await;
    let invented = send(json!({ "id": UNKNOWN })).await;
    assert_eq!(foreign.field_errors()["items.0.catalog_item_id"], "unknown");
    assert_eq!(foreign.fingerprint(), invented.fingerprint());
}

#[tokio::test]
async fn item_excluido_do_catalogo_no_meio() {
    let desk = Desk::new().await;
    let item = desk.catalog("10.00").await;
    let budget = desk.budget("Título").await;
    let reply = desk.delete(&format!("/catalog/{}", id(&item))).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    let mut data = with(
        content(&budget),
        "items",
        vec![three_items()[0].clone(), copied(&item, "10.00")],
    );
    let refused = desk.put(&budget, data.clone()).await;
    let errors = refused.field_errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors["items.1.catalog_item_id"], "unknown");
    data["items"][1]["catalog_item_id"] = Value::Null;
    assert_eq!(desk.save(&budget, data).await["total"], "55.00");
}

#[tokio::test]
async fn item_excluido_enquanto_se_salva() {
    let desk = Desk::new().await;
    let item = desk.catalog("10.00").await;
    let budget = desk.budget("Título").await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    hold(&mut gate, "DELETE FROM catalog_items WHERE id = $1", &item).await;
    let release = async {
        desk.app.db.wait_blocked(&mut gate, 1).await;
        gate.commit().await.unwrap();
    };
    let data = with(content(&budget), "items", vec![copied(&item, "10.00")]);
    let (reply, ()) = tokio::join!(desk.put(&budget, data), release);
    assert_eq!(reply.problem(), (422, "validation"), "{:?}", reply.body);
    assert_eq!(reply.field_errors()["items.0.catalog_item_id"], "unknown");
}

#[tokio::test]
async fn salvar_sem_mudar_nada() {
    let desk = Desk::new().await;
    let budget = desk.priced().await;
    let before = desk.audited_budgets().await;
    let mut data = content(&budget);
    data["title"] = json!(" Reforma ");
    data["items"][0]["discount"] = off("percent", "10");
    data["items"][0]["quantity"] = json!("1.500");
    data["items"][2]["discount"] = off("amount", "0");
    assert_eq!(desk.save(&budget, data).await, budget);
    assert_eq!(desk.audited_budgets().await, before);
}

#[tokio::test]
async fn auditoria_diz_campos_e_total() {
    let desk = Desk::new().await;
    let created = desk.budget("Reforma").await;
    let saved = desk.save(&created, priced(&created)).await;
    let data = with(content(&saved), "title", "Sigiloso");
    let saved = desk.save(&saved, with(data, "notes", "Sigiloso")).await;
    assert_eq!(saved["revision"], 3);
    let events = desk.audited_budgets().await;
    let total = json!({ "from": "0.00", "to": "74.03" });
    assert_eq!(
        events[1..],
        [
            (
                "budget.updated".to_owned(),
                json!({ "fields": ["items", "discount"], "total": total })
            ),
            (
                "budget.updated".to_owned(),
                json!({ "fields": ["title", "notes"] })
            ),
        ]
    );
}

#[tokio::test]
async fn revisao_antiga_e_recusada() {
    let desk = Desk::new().await;
    let created = desk.budget("Reforma").await;
    let saved = desk.save(&created, priced(&created)).await;
    for revision in [1, 3] {
        let old = with(created.clone(), "revision", revision);
        let reply = desk.put(&old, content(&created)).await;
        assert_eq!(reply.problem(), (409, "stale"), "{revision}");
    }
    assert_eq!(desk.read(&created).await, saved);
}

#[tokio::test]
async fn duas_edicoes_ao_mesmo_tempo() {
    let desk = Desk::new().await;
    let budget = desk.budget("Reforma").await;
    let filled = |name: &str| {
        let item = with(three_items()[0].clone(), "name", name);
        with(content(&budget), "items", vec![item; 3])
    };
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    hold(
        &mut gate,
        "SELECT 1 FROM budgets WHERE id = $1 FOR UPDATE",
        &budget,
    )
    .await;
    let release = async {
        desk.app.db.wait_blocked(&mut gate, 2).await;
        gate.commit().await.unwrap();
    };
    let (first, second, ()) = tokio::join!(
        desk.put(&budget, filled("Um")),
        desk.put(&budget, filled("Dois")),
        release
    );
    let mut statuses = [first.status.as_u16(), second.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409], "{first:?} {second:?}");
    let winner = if first.status == StatusCode::OK {
        first.body
    } else {
        second.body
    };
    assert_eq!(desk.read(&budget).await, winner);
    assert_eq!(winner["items"].as_array().unwrap().len(), 3);
}

/// Quem lê no meio de um salvamento vê a versão antiga inteira, nunca o total de uma com os itens
/// da outra.
#[tokio::test]
async fn leitura_nao_mistura_edicoes() {
    let desk = Desk::new().await;
    let budget = desk.priced().await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    sqlx::query("LOCK TABLE budget_items IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *gate)
        .await
        .unwrap();
    let release = async {
        desk.app.db.wait_blocked(&mut gate, 1).await;
        let change = "UPDATE budgets SET subtotal = 1, discount_total = 0, total = 1,
                        discount_kind = NULL, discount_value = NULL WHERE id = $1";
        hold(&mut gate, change, &budget).await;
        hold(
            &mut gate,
            "DELETE FROM budget_items WHERE budget_id = $1 AND position > 1",
            &budget,
        )
        .await;
        gate.commit().await.unwrap();
    };
    let (during, ()) = tokio::join!(desk.read(&budget), release);
    assert_eq!(during, budget);
    let after = desk.read(&budget).await;
    assert_eq!(after["total"], "1.00");
    assert_eq!(after["items"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn trocar_o_cliente() {
    let desk = Desk::new().await;
    let budget = desk.budget("Título").await;
    let bia = desk.add("/customers", customer("Bia")).await;
    let caio = desk.add("/customers", customer("Caio")).await;
    let scene = &desk;
    let archive = |customer: &Value| {
        let rest = format!("/customers/{}/archive", id(customer));
        async move {
            let reply = scene.call(Method::POST, &rest, None).await;
            assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
        }
    };
    let data = with(content(&budget), "customer_id", bia["id"].clone());
    let saved = desk.save(&budget, data).await;
    assert_eq!(saved["customer"]["name"], "Bia");
    let (_, changes) = desk.audited_budgets().await.pop().unwrap();
    assert_eq!(changes, json!({ "fields": ["customer"] }));

    archive(&caio).await;
    let data = with(content(&saved), "customer_id", caio["id"].clone());
    let refused = desk.put(&saved, data).await;
    assert_eq!(refused.field_errors()["customer_id"], "archived");

    // Arquivar o cliente de um orçamento não impede quem o está editando.
    archive(&bia).await;
    let data = with(content(&saved), "title", "Outro título");
    let saved = desk.save(&saved, data).await;
    assert_eq!(saved["customer"]["archived"], true);
}

#[tokio::test]
async fn o_maior_orcamento_cabe() {
    let desk = Desk::new().await;
    let budget = desk.budget(&"😀".repeat(120)).await;
    let item = json!({
        "catalog_item_id": null, "name": "😀".repeat(120), "description": "😀".repeat(500),
        "unit": "😀".repeat(12), "quantity": "999.999", "unit_price": "4999999.99",
        "discount": off("percent", "99.99"),
    });
    let data = with(content(&budget), "notes", "😀".repeat(2000));
    let data = with(data, "items", vec![item; 200]);
    assert!(data.to_string().len() > 500_000);
    let saved = desk.save(&budget, data).await;
    assert_eq!(saved["items"].as_array().unwrap().len(), 200);
}

#[tokio::test]
async fn duplicar() {
    let desk = Desk::new().await;
    let item = desk.catalog("10.00").await;
    let created = desk.budget("Reforma").await;
    let mut data = priced(&created);
    data["items"][2] = copied(&item, "0.13");
    data["notes"] = json!("Observação");
    data["valid_until"] = json!("2020-01-31");
    let original = desk.save(&created, data).await;
    let changed = json!({ "revision": 1, "item": catalog_data("99.00") });
    let one = format!("/catalog/{}", id(&item));
    desk.call(Method::PUT, &one, Some(changed)).await;

    let reply = desk.act(&original, "duplicate").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    let copy = reply.body;
    assert_eq!(copy["number"], 2);
    assert_eq!(copy["revision"], 1);
    assert_eq!(copy["valid_until"], Value::Null);
    for field in [
        "customer",
        "title",
        "notes",
        "items",
        "discount",
        "subtotal",
        "discount_total",
        "total",
    ] {
        assert_eq!(copy[field], original[field], "{field}");
    }
    assert_ne!(copy["id"], original["id"]);
    assert_eq!(desk.read(&original).await, original);
    let (action, changes) = desk.audited_budgets().await.pop().unwrap();
    assert_eq!(action, "budget.created");
    let expected = json!({ "number": 2, "copied_from": 1, "total": "74.03" });
    assert_eq!(changes, expected);
}

#[tokio::test]
async fn duplicar_com_cliente_arquivado() {
    let desk = Desk::new().await;
    let budget = desk.priced().await;
    let customer = format!("/customers/{}", id(&desk.customer));
    desk.call(Method::POST, &format!("{customer}/archive"), None)
        .await;
    let reply = desk.act(&budget, "duplicate").await;
    assert_eq!(reply.problem(), (409, "customer-archived"));
    desk.call(Method::POST, &format!("{customer}/restore"), None)
        .await;
    assert_eq!(desk.budget("Título").await["number"], 2);
}

/// Quem exclui o cliente confere os orçamentos dele, e quem duplica confere o cliente: um não pode
/// ficar esperando o outro.
#[tokio::test]
async fn duplicar_enquanto_se_exclui_o_cliente() {
    let desk = Desk::new().await;
    let budget = desk.priced().await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    let customer = "SELECT 1 FROM customers WHERE id = $1 FOR UPDATE";
    hold(&mut gate, customer, &desk.customer).await;
    let copying = async {
        desk.app.db.wait_blocked(&mut gate, 1).await;
        let release = async {
            desk.app.db.wait_blocked(&mut gate, 2).await;
            gate.rollback().await.unwrap();
        };
        tokio::join!(desk.act(&budget, "duplicate"), release).0
    };
    let customer = format!("/customers/{}", id(&desk.customer));
    let (deletion, copy) = tokio::join!(desk.delete(&customer), copying);
    assert_eq!(copy.status, StatusCode::CREATED, "{:?}", copy.body);
    assert_eq!(deletion.problem(), (409, "in-use"), "{:?}", deletion.body);
}

/// Duplicar pode esperar por quem mexe num item do catálogo, mas não faz a empresa inteira esperar.
#[tokio::test]
async fn duplicar_nao_segura_a_numeracao() {
    let desk = Desk::new().await;
    let item = desk.catalog("10.00").await;
    let budget = desk.budget("Título").await;
    let data = with(content(&budget), "items", vec![copied(&item, "10.00")]);
    let budget = desk.save(&budget, data).await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    let locked = "SELECT 1 FROM catalog_items WHERE id = $1 FOR UPDATE";
    hold(&mut gate, locked, &item).await;
    let creating = async {
        desk.app.db.wait_blocked(&mut gate, 1).await;
        let created = tokio::time::timeout(Duration::from_secs(5), desk.budget("Outro")).await;
        gate.rollback().await.unwrap();
        created.expect("a criação esperou pela duplicação")
    };
    let (copy, created) = tokio::join!(desk.act(&budget, "duplicate"), creating);
    assert_eq!(copy.status, StatusCode::CREATED, "{:?}", copy.body);
    assert_eq!(created["number"], 2);
    assert_eq!(copy.body["number"], 3);
}

#[tokio::test]
async fn duplicar_respeita_o_limite() {
    let desk = Desk::new().await;
    let reply = desk
        .near_the_limit(0, async {
            let last = desk.get("/budgets").await.body["items"][0].clone();
            desk.act(&last, "duplicate").await
        })
        .await;
    assert_eq!(reply.problem(), (409, "budget-limit"));
}

#[tokio::test]
async fn arquivar_e_desarquivar() {
    let desk = Desk::new().await;
    let budget = desk.budget("Título").await;
    for (action, active, archived) in [("archive", 0, 1), ("restore", 1, 0)] {
        for _ in 0..2 {
            let reply = desk.act(&budget, action).await;
            assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
        }
        assert_eq!(numbers(&desk.get("/budgets").await).len(), active);
        let reply = desk.get("/budgets?archived=true").await;
        assert_eq!(numbers(&reply).len(), archived);
        if action == "archive" {
            // Quem estava editando enquanto isso ainda consegue salvar.
            let data = with(content(&budget), "title", "Outro");
            assert_eq!(desk.save(&budget, data).await["archived"], true);
        }
    }
    let actions: Vec<String> = desk
        .audited_budgets()
        .await
        .into_iter()
        .map(|(action, _)| action)
        .collect();
    assert_eq!(
        actions,
        [
            "budget.created",
            "budget.archived",
            "budget.updated",
            "budget.restored"
        ]
    );
}

#[tokio::test]
async fn excluir_leva_os_itens() {
    let desk = Desk::new().await;
    let budget = desk.priced().await;
    let one = format!("/budgets/{}", id(&budget));
    let reply = desk.delete(&one).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    for reply in [
        desk.get(&one).await,
        desk.delete(&one).await,
        desk.put(&budget, content(&budget)).await,
    ] {
        assert_eq!(reply.problem(), (404, "not-found"));
    }
    let mut tx = desk.app.db.context(Some(desk.tenant.id), None).await;
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM budget_items")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(left, 0);
    let last = desk.audited_budgets().await.pop().unwrap();
    let expected = json!({ "number": 1, "total": "74.03" });
    assert_eq!(last, ("budget.deleted".to_owned(), expected));
}

/// Sem o registro da auditoria, nada muda, nem o contador.
#[tokio::test]
async fn orcamento_e_auditoria_andam_juntos() {
    let desk = Desk::new().await;
    desk.app.db.break_audit().await;
    let broken = TestApp::with(|state| state.db = crate::common::unaudited_pool()).await;
    let budget = desk.budget("Título").await;
    let one = format!("/budgets/{}", id(&budget));
    let update = json!({ "revision": 1, "budget": priced(&budget) });
    for (method, rest, body) in [
        (
            Method::POST,
            "/budgets".to_owned(),
            Some(desk.heading("Outro")),
        ),
        (Method::PUT, one.clone(), Some(update)),
        (Method::POST, format!("{one}/duplicate"), None),
        (Method::POST, format!("{one}/archive"), None),
        (Method::DELETE, one, None),
    ] {
        let path = format!("/v1/t/{}{rest}", desk.tenant.slug);
        let reply = broken
            .call(method, &path, body)
            .session(&desk.ana.session)
            .await;
        assert_eq!(reply.problem(), (500, "internal-error"), "{rest}");
    }
    assert_eq!(desk.get("/budgets").await.body["total"], 1);
    assert_eq!(desk.read(&budget).await, budget);
    assert_eq!(desk.budget("Título").await["number"], 2);
}
