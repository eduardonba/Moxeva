//! O que muda num orçamento quando ele tem proposta.
use api::shared::token::Token;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    budget_changes::copied,
    budgets::{Desk, content, hold, id, three_items},
    common::app::Reply,
    customers::{customer, with},
    proposals::{STATES, shown},
};

/// As versões de um orçamento, e a situação que ele mostra.
const CASES: [(&[&str], &str); 14] = [
    (&[], "none"),
    (&["draft"], "draft"),
    (&["sent"], "sent"),
    (&["viewed"], "viewed"),
    (&["late"], "expired"),
    (&["approved"], "approved"),
    (&["viewed", "draft"], "viewed"),
    (&["late", "draft"], "draft"),
    (&["rejected"], "rejected"),
    (&["rejected", "canceled"], "canceled"),
    (&["expired", "rejected"], "rejected"),
    (&["canceled", "late"], "expired"),
    (&["rejected", "sent"], "sent"),
    (&["rejected", "approved", "draft"], "approved"),
];

fn one(budget: &Value) -> String {
    format!("/budgets/{}", id(budget))
}

impl Desk {
    async fn planted(&self, title: &str, states: &[&str]) -> Value {
        let budget = self.offer(title).await;
        for (version, state) in (1..).zip(states) {
            self.plant(&budget, version, state).await;
        }
        budget
    }

    async fn listed(&self, query: &str) -> Vec<Value> {
        let reply = self.get(&format!("/budgets{query}")).await;
        assert_eq!(reply.status, StatusCode::OK, "{query}: {:?}", reply.body);
        let items = reply.body["items"].as_array().unwrap().clone();
        assert_eq!(reply.body["total"], items.len(), "{query}");
        items
    }

    async fn client_approves(&self, token: &Token) -> Reply {
        let body = json!({
            "token": token.expose(), "decision": "approved", "name": "Maria", "note": null,
        });
        self.app.post("/v1/public/proposals/answer", body).await
    }

    /// Envia com 45,00, muda o orçamento para 80,03, e o cliente aprova o que recebeu.
    async fn approved(&self) -> Value {
        let budget = self.offer("Reforma").await;
        let data = with(content(&budget), "notes", "Notas do envio");
        let budget = self.save(&budget, data).await;
        let (_, token) = self.sent(&budget).await;
        let data = with(content(&budget), "items", three_items());
        let data = with(with(data, "title", "Outro título"), "notes", "Outras");
        let budget = self.save(&budget, data).await;
        let reply = self.client_approves(&token).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        budget
    }
}

#[tokio::test]
async fn situacao_na_primeira_que_valer() {
    let desk = Desk::new().await;
    for (n, (states, expected)) in CASES.into_iter().enumerate() {
        let budget = desk.planted(&format!("Caso {n}"), states).await;
        let page = desk.read(&budget).await;
        assert_eq!(page["state"], expected, "página: {states:?}");
        let listed = &desk.listed("").await[0];
        assert_eq!(listed["id"], budget["id"]);
        assert_eq!(listed["state"], expected, "lista: {states:?}");
        assert_eq!(page["locked"], states.contains(&"approved"), "{states:?}");
        let was_sent = states.iter().any(|state| *state != "draft");
        assert_eq!(page["customer_locked"], was_sent, "{states:?}");
        let versions: Vec<_> = page["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .map(|proposal| (proposal["version"].clone(), proposal["state"].clone()))
            .collect();
        let mut expected: Vec<_> = (1..)
            .zip(states)
            .map(|(version, state)| (json!(version), json!(shown(state))))
            .collect();
        expected.reverse();
        assert_eq!(versions, expected);
    }
}

#[tokio::test]
async fn versoes_na_pagina_do_orcamento() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, _) = desk.sent(&budget).await;
    let draft = desk.draft(&budget).await;
    let data = with(content(&budget), "items", three_items());
    let page = desk.save(&budget, data).await;
    let versions = json!([
        {
            "id": draft["id"], "version": 2, "state": "draft", "total": "80.03",
            "sent_at": null, "closed_at": null,
        },
        {
            "id": sent["id"], "version": 1, "state": "sent", "total": "45.00",
            "sent_at": sent["sent_at"], "closed_at": null,
        },
    ]);
    assert_eq!(page["proposals"], versions);
    let budget = desk.offer("Vencida").await;
    let (late, _) = desk.plant(&budget, 1, "late").await;
    let page = desk.read(&budget).await;
    assert_eq!(
        page["proposals"][0]["closed_at"],
        desk.proposal(&late).await["closed_at"]
    );
}

#[tokio::test]
async fn filtro_por_situacao() {
    let desk = Desk::new().await;
    let mut planted = Vec::new();
    for (n, (states, expected)) in CASES.into_iter().enumerate() {
        let budget = desk.planted(&format!("Caso {n}"), states).await;
        planted.push((id(&budget).to_owned(), expected));
    }
    for filter in [
        "none", "draft", "sent", "viewed", "approved", "rejected", "expired", "canceled", "open",
    ] {
        let expected: Vec<_> = planted
            .iter()
            .rev()
            .filter(|(_, state)| {
                *state == filter || (filter == "open" && ["sent", "viewed"].contains(state))
            })
            .map(|(id, _)| id.clone())
            .collect();
        assert!(!expected.is_empty(), "{filter}");
        let found = desk.listed(&format!("?state={filter}")).await;
        let found: Vec<_> = found.iter().map(|item| id(item).to_owned()).collect();
        assert_eq!(found, expected, "{filter}");
    }
    let reply = desk.get("/budgets?state=x").await;
    assert_eq!(reply.problem(), (422, "validation"));

    // Junto com os outros filtros.
    let joao = desk.add("/customers", customer("João")).await;
    let body = json!({ "customer_id": joao["id"], "title": "Caso do João" });
    let budget = desk.add("/budgets", body).await;
    desk.plant(&budget, 1, "rejected").await;
    let of_joao = format!("customer={}", id(&joao));
    for (query, total) in [
        ("state=rejected&q=joao".to_owned(), 1),
        ("state=rejected&q=caso".to_owned(), 3),
        (format!("state=rejected&{of_joao}"), 1),
        (format!("state=sent&{of_joao}"), 0),
        ("state=rejected&archived=true".to_owned(), 0),
    ] {
        assert_eq!(
            desk.listed(&format!("?{query}")).await.len(),
            total,
            "{query}"
        );
    }
    desk.act(&budget, "archive").await;
    let found = desk.listed("?state=rejected&archived=true").await;
    assert_eq!(found[0]["id"], budget["id"]);
}

#[tokio::test]
async fn aprovado_mostra_o_que_foi_aprovado() {
    let desk = Desk::new().await;
    let budget = desk.approved().await;
    let page = desk.read(&budget).await;
    assert_eq!(page["title"], "Reforma");
    assert_eq!(page["notes"], "Notas do envio");
    assert_eq!(page["total"], "45.00");
    assert_eq!(page["subtotal"], "45.00");
    let mut item = three_items()[0].clone();
    item["total"] = json!("45.00");
    item["discount"]["value"] = json!("10.00");
    assert_eq!(page["items"], json!([item]));
    assert_eq!(page["locked"], true);
    // Do orçamento continuam vindo o número, o cliente e a revisão.
    for field in ["id", "number", "customer", "revision", "created_at"] {
        assert_eq!(page[field], budget[field], "{field}");
    }
    let of_customer = format!("?customer={}", id(&budget["customer"]));
    for query in ["", of_customer.as_str(), "?state=approved"] {
        let listed = &desk.listed(query).await[0];
        assert_eq!(listed["total"], "45.00", "{query}");
        assert_eq!(listed["title"], "Outro título", "o da busca");
    }
}

#[tokio::test]
async fn aprovado_nao_se_edita() {
    let desk = Desk::new().await;
    let budget = desk.approved().await;
    let before = desk.read(&budget).await;
    for revision in [budget["revision"].clone(), json!(1)] {
        let seen = with(budget.clone(), "revision", revision);
        let data = with(content(&budget), "title", "Mudado");
        let reply = desk.put(&seen, data).await;
        assert_eq!(reply.problem(), (409, "already-approved"));
    }
    assert_eq!(desk.read(&budget).await, before);
    assert_eq!(desk.listed("").await[0]["title"], "Outro título");
}

#[tokio::test]
async fn duplicar_parte_do_aprovado() {
    let desk = Desk::new().await;
    let budget = desk.approved().await;
    let copy = desk.act(&budget, "duplicate").await;
    assert_eq!(copy.status, StatusCode::CREATED, "{:?}", copy.body);
    let approved = desk.read(&budget).await;
    for field in ["title", "notes", "items", "total", "customer", "discount"] {
        assert_eq!(copy.body[field], approved[field], "{field}");
    }
    assert_eq!(copy.body["valid_until"], Value::Null);
    assert_eq!(copy.body["state"], "none");
    assert_eq!(copy.body["locked"], false);

    // Dois itens do catálogo foram aprovados. Um deles saiu do catálogo antes da resposta.
    let (kept, gone) = (desk.catalog("10.00").await, desk.catalog("20.00").await);
    let budget = desk.budget("Com catálogo").await;
    let items = json!([copied(&kept, "10.00"), copied(&gone, "20.00")]);
    let budget = desk
        .save(&budget, with(content(&budget), "items", items))
        .await;
    let (_, token) = desk.sent(&budget).await;
    let data = with(content(&budget), "items", json!([]));
    desk.save(&budget, data).await;
    let path = format!("/catalog/{}", id(&gone));
    assert_eq!(desk.delete(&path).await.status, StatusCode::NO_CONTENT);
    desk.client_approves(&token).await;
    let copy = desk.act(&budget, "duplicate").await;
    assert_eq!(copy.status, StatusCode::CREATED, "{:?}", copy.body);
    let items = &copy.body["items"];
    assert_eq!(items[0]["catalog_item_id"], kept["id"]);
    assert_eq!(items[1]["catalog_item_id"], Value::Null);
    assert_eq!(items[1]["name"], "Consulta");
    assert_eq!(copy.body["total"], "30.00");
}

#[tokio::test]
async fn sem_aprovacao_duplica_o_atual() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    desk.sent(&budget).await;
    let data = with(content(&budget), "items", three_items());
    desk.save(&budget, data).await;
    let copy = desk.act(&budget, "duplicate").await;
    assert_eq!(copy.body["total"], "80.03");
}

#[tokio::test]
async fn cliente_fica_preso_no_primeiro_envio() {
    let desk = Desk::new().await;
    let other = desk.add("/customers", customer("Outro")).await;
    let budget = desk.offer("Só rascunho").await;
    let draft = desk.draft(&budget).await;
    let data = with(content(&budget), "customer_id", other["id"].clone());
    let saved = desk.save(&budget, data).await;
    assert_eq!(saved["customer"]["name"], "Outro");
    let draft = desk.proposal(&draft).await;
    assert_eq!(draft["document"]["customer"]["name"], "Outro");

    for state in ["sent", "late", "rejected", "canceled"] {
        let budget = desk.planted("Enviada", &[state]).await;
        let data = with(content(&budget), "customer_id", other["id"].clone());
        let reply = desk.put(&budget, data).await;
        assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY, "{state}");
        assert_eq!(reply.field_errors()["customer_id"], "locked", "{state}");
        let same = with(content(&budget), "title", "Só o título");
        assert_eq!(desk.save(&budget, same).await["title"], "Só o título");
    }
}

#[tokio::test]
async fn arquivar_com_proposta() {
    let desk = Desk::new().await;
    for state in STATES {
        let budget = desk.planted("Reforma", &[state]).await;
        let reply = desk.act(&budget, "archive").await;
        let open = ["sent", "viewed"].contains(&state);
        if open {
            assert_eq!(reply.problem(), (409, "proposal-sent"), "{state}");
        } else {
            assert_eq!(reply.status, StatusCode::NO_CONTENT, "{state}");
        }
        assert_eq!(desk.read(&budget).await["archived"], !open, "{state}");
    }
}

#[tokio::test]
async fn excluir_com_proposta() {
    let desk = Desk::new().await;
    for state in STATES {
        let budget = desk.planted("Reforma", &[state]).await;
        let reply = desk.delete(&one(&budget)).await;
        assert_eq!(reply.problem(), (409, "has-proposals"), "{state}");
        desk.read(&budget).await;
    }
    let budget = desk.offer("Reforma").await;
    let draft = desk.draft(&budget).await;
    let path = format!("/proposals/{}", id(&draft));
    assert_eq!(desk.delete(&path).await.status, StatusCode::NO_CONTENT);
    let reply = desk.delete(&one(&budget)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn excluir_enquanto_nasce_a_proposta() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    let lock = "SELECT 1 FROM budgets WHERE id = $1 FOR UPDATE";
    hold(&mut gate, lock, &budget).await;
    let path = one(&budget);
    let (created, deleted) = desk
        .queue(gate, desk.ask_draft(&budget), desk.delete(&path))
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{:?}", created.body);
    assert_eq!(deleted.problem(), (409, "has-proposals"));
}

/// A edição não prende propostas. Se a aprovação chega no meio, o que vale é o aprovado.
#[tokio::test]
async fn aprovacao_no_meio_de_uma_edicao() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    let item = desk.catalog("10.00").await;
    let data = with(content(&budget), "items", json!([copied(&item, "10.00")]));
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    let lock = "SELECT 1 FROM catalog_items WHERE id = $1 FOR UPDATE";
    hold(&mut gate, lock, &item).await;
    let approve = async {
        desk.app.db.wait_blocked(&mut gate, 1).await;
        let approved = desk.client_approves(&token).await;
        gate.commit().await.unwrap();
        approved
    };
    let (saved, approved) = tokio::join!(desk.put(&budget, data), approve);
    assert_eq!(approved.status, StatusCode::OK, "{:?}", approved.body);
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    let page = desk.read(&budget).await;
    assert_eq!(page["total"], "45.00");
    assert_eq!(page["state"], "approved");
}

/// Quem só lê vê a situação e as versões, sem nada que leve ao cliente.
#[tokio::test]
async fn leitura_ve_a_situacao() {
    let desk = Desk::new().await;
    let reader = desk.app.joins(&desk.tenant, "viewer").await;
    let budget = desk.planted("Reforma", &["sent"]).await;
    for path in ["/budgets".to_owned(), one(&budget)] {
        let reply = desk
            .call_as(&reader.session, Method::GET, &path, None)
            .await;
        assert_eq!(reply.status, StatusCode::OK);
        crate::proposals::assert_no_link(&reply);
    }
}
