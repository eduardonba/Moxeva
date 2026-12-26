//! Histórico de um orçamento, lido da auditoria.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    budget_preview::off,
    budgets::{Desk, content, id, three_items},
    customers::with,
};

/// Eventos sem a data, que muda a cada execução.
fn undated(reply: &Value) -> Vec<Value> {
    let mut events = reply["items"]
        .as_array()
        .unwrap_or_else(|| panic!("{reply:?}"))
        .clone();
    for event in &mut events {
        let at = event.as_object_mut().unwrap().remove("at").unwrap();
        assert!(at.as_str().unwrap().ends_with('Z'), "{at}");
    }
    events
}

fn event(action: &str, by: &str) -> Value {
    json!({ "action": action, "by": by, "fields": [], "total": null, "copied_from": null })
}

#[tokio::test]
async fn historico_conta_o_que_houve() {
    let desk = Desk::new().await;
    let created = desk.budget("Reforma").await;
    let sales = desk.app.joins(&desk.tenant, "sales").await;
    let data = with(content(&created), "items", three_items());
    let body = json!({ "revision": 1, "budget": with(data, "discount", off("percent", "7.5")) });
    let one = format!("/budgets/{}", id(&created));
    let reply = desk
        .call_as(&sales.session, Method::PUT, &one, Some(body))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    desk.act(&created, "archive").await;
    desk.act(&created, "restore").await;
    // Quem saiu da empresa continua com nome.
    let member = format!("/members/{}", sales.member);
    let reply = desk.delete(&member).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);

    let reply = desk.get(&format!("{one}/history")).await;
    let mut updated = event("updated", "sales");
    updated["fields"] = json!(["items", "discount"]);
    updated["total"] = json!({ "from": "0.00", "to": "74.03" });
    assert_eq!(
        undated(&reply.body),
        [
            event("restored", "owner"),
            event("archived", "owner"),
            updated,
            event("created", "owner"),
        ]
    );
    assert_eq!(reply.body["total"], 4);

    let copy = desk.act(&created, "duplicate").await.body;
    let reply = desk.get(&format!("/budgets/{}/history", id(&copy))).await;
    let mut copied = event("created", "owner");
    copied["copied_from"] = json!(1);
    assert_eq!(undated(&reply.body), [copied]);
}

#[tokio::test]
async fn historico_so_do_orcamento() {
    let desk = Desk::new().await;
    let budget = desk.budget("Um").await;
    desk.budget("Outro").await;
    let viewer = desk.app.joins(&desk.tenant, "viewer").await;
    let one = format!("/budgets/{}", id(&budget));
    let denied = desk
        .call_as(&viewer.session, Method::DELETE, &one, None)
        .await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);

    let history = format!("{one}/history");
    let reply = desk
        .call_as(&viewer.session, Method::GET, &history, None)
        .await;
    assert_eq!(undated(&reply.body), [event("created", "owner")]);
    for hidden in ["Navegador", "203.0.113", "ip", "user_agent"] {
        assert!(!reply.text.contains(hidden), "{hidden}: {}", reply.text);
    }
    desk.delete(&one).await;
    assert_eq!(desk.get(&history).await.problem(), (404, "not-found"));
}

#[tokio::test]
async fn historico_vem_em_paginas() {
    let desk = Desk::new().await;
    let mut budget = desk.budget("Título 0").await;
    for n in 1..=25 {
        let data = with(content(&budget), "title", format!("Título {n}"));
        budget = desk.save(&budget, data).await;
    }
    let history = format!("/budgets/{}/history", id(&budget));
    let first = desk.get(&history).await;
    assert_eq!(first.body["total"], 26);
    assert_eq!(undated(&first.body).len(), 25);
    let last = desk.get(&format!("{history}?page=2")).await;
    assert_eq!(undated(&last.body), [event("created", "owner")]);
}
