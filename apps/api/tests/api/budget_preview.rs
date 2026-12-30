//! Prévia do total: a mesma conta do salvamento, sem gravar nada.
use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::budgets::Desk;

pub fn figures(quantity: &str, unit_price: &str, discount: Value) -> Value {
    json!({ "quantity": quantity, "unit_price": unit_price, "discount": discount })
}

pub fn off(kind: &str, value: &str) -> Value {
    json!({ "kind": kind, "value": value })
}

#[tokio::test]
async fn previa_calcula_sem_gravar() {
    let desk = Desk::new().await;
    let sent = json!({
        "items": [figures("1.5", "33.33", off("percent", "10"))], "discount": null,
    });
    let reply = desk.post("/budgets/preview", sent).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let expected = json!({
        "lines": ["45.00"], "subtotal": "45.00", "discount_total": "0.00", "total": "45.00",
    });
    assert_eq!(reply.body, expected);
    assert_eq!(desk.get("/budgets").await.body["total"], 0);
    assert!(desk.audited_budgets().await.is_empty());
    assert_eq!(desk.budget("Título").await["number"], 1);
}

#[tokio::test]
async fn previa_recusa_e_diz_onde() {
    let desk = Desk::new().await;
    let one = |quantity: &str, price: &str, discount: Value| json!({ "items": [figures(quantity, price, discount)], "discount": null });
    let many = vec![figures("1", "1", Value::Null); 201];
    for (sent, field, code) in [
        (
            one("3", "33.335", Value::Null),
            "items.0.unit_price",
            "invalid_amount",
        ),
        (
            one("0", "1", Value::Null),
            "items.0.quantity",
            "invalid_quantity",
        ),
        (
            one("1", "1", off("percent", "100.01")),
            "items.0.discount",
            "invalid_discount",
        ),
        (
            one("1", "1", off("percent", "12.345")),
            "items.0.discount",
            "invalid_discount",
        ),
        (
            one("1", "1", off("amount", "-1")),
            "items.0.discount",
            "invalid_discount",
        ),
        (
            one("1", "1", off("amount", "1.01")),
            "items.0.discount",
            "discount_too_large",
        ),
        (
            one("2", "999999999999.99", Value::Null),
            "items.0",
            "total_too_large",
        ),
        (
            json!({ "items": [], "discount": off("amount", "0.01") }),
            "discount",
            "discount_too_large",
        ),
        (
            json!({ "items": vec![figures("1", "600000000000", Value::Null); 2], "discount": null }),
            "total",
            "total_too_large",
        ),
        (
            json!({ "items": many, "discount": null }),
            "items",
            "too_many",
        ),
    ] {
        let reply = desk.post("/budgets/preview", sent).await;
        assert_eq!(reply.problem(), (422, "validation"), "{field} {code}");
        let errors = reply.field_errors();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(
            errors.get(field).map(String::as_str),
            Some(code),
            "{errors:?}"
        );
    }
    let number = json!({ "quantity": 1.5, "unit_price": "1", "discount": null });
    let reply = desk
        .post(
            "/budgets/preview",
            json!({ "items": [number], "discount": null }),
        )
        .await;
    assert_eq!(reply.problem(), (422, "validation"));
}

#[tokio::test]
async fn previa_aceita_duzentos_itens() {
    let desk = Desk::new().await;
    let items: Vec<Value> = (1..=200)
        .map(|n| figures(&n.to_string(), "1", Value::Null))
        .collect();
    let sent = json!({ "items": items, "discount": null });
    let reply = desk.post("/budgets/preview", sent).await;
    let expected: Vec<String> = (1..=200).map(|n| format!("{n}.00")).collect();
    assert_eq!(reply.body["lines"], json!(expected));
    assert_eq!(reply.body["total"], "20100.00");
}
