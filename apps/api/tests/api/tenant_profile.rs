//! Dados da empresa que aparecem nas propostas.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    budgets::Desk,
    common::{
        app::{Reply, TestApp},
        unaudited_pool,
    },
    customers::{CNPJ, CPF, with},
};

const PROFILE: &str = "/profile";

/// Empresa que ainda não preencheu nada.
pub fn blank() -> Value {
    json!({
        "legal_name": null, "document": null, "email": null, "phone": null, "address": null,
        "proposal_terms": null,
    })
}

impl Desk {
    pub async fn put_profile(&self, profile: Value) -> Reply {
        self.call(Method::PUT, PROFILE, Some(profile)).await
    }

    async fn profile(&self) -> Value {
        let reply = self.get(PROFILE).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        reply.body
    }

    async fn profile_events(&self) -> Vec<Value> {
        let events = self.app.db.events(self.tenant.id).await;
        events
            .into_iter()
            .filter(|(action, ..)| action == "tenant.profile_updated")
            .map(|(_, _, changes)| changes)
            .collect()
    }
}

#[tokio::test]
async fn perfil_comeca_vazio() {
    let desk = Desk::new().await;
    assert_eq!(desk.profile().await, blank());
}

#[tokio::test]
async fn salva_e_le_de_volta() {
    let desk = Desk::new().await;
    let sent = json!({
        "legal_name": "  Ateliê   Lume Ltda ", "document": "12.abc.345/01de-35",
        "email": " Contato@Lume.Example ", "phone": "(11) 98765-4321",
        "address": {
            "postal_code": "01310-100", "street": "Rua das Flores", "number": "10",
            "complement": " ", "district": "Centro", "city": "São Paulo", "state": "sp",
        },
        "proposal_terms": "Pagamento em 2 vezes.\r\nPrazo de 30 dias.",
    });
    let expected = json!({
        "legal_name": "Ateliê Lume Ltda", "document": CNPJ, "email": "contato@lume.example",
        "phone": "(11) 98765-4321",
        "address": {
            "postal_code": "01310100", "street": "Rua das Flores", "number": "10",
            "complement": null, "district": "Centro", "city": "São Paulo", "state": "SP",
        },
        "proposal_terms": "Pagamento em 2 vezes.\nPrazo de 30 dias.",
    });
    // O segundo pedido não muda nada: responde igual e não registra nada.
    for _ in 0..2 {
        let reply = desk.put_profile(sent.clone()).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        assert_eq!(reply.body, expected);
    }
    assert_eq!(desk.profile().await, expected);

    let changed = with(expected, "phone", "(11) 3333-4444");
    let reply = desk.put_profile(changed.clone()).await;
    assert_eq!(reply.body, changed);
    let all = [
        "legal_name",
        "document",
        "email",
        "phone",
        "address",
        "proposal_terms",
    ];
    assert_eq!(
        desk.profile_events().await,
        [json!({ "fields": all }), json!({ "fields": ["phone"] })]
    );
}

#[tokio::test]
async fn cpf_ou_cnpj() {
    let desk = Desk::new().await;
    for (typed, kept) in [
        ("529.982.247-25", CPF),
        ("12.345.678/0001-95", "12345678000195"),
        ("12.ABC.345/01DE-35", CNPJ),
    ] {
        let reply = desk.put_profile(with(blank(), "document", typed)).await;
        assert_eq!(reply.body["document"], kept, "{:?}", reply.body);
    }
    for typed in [
        "529.982.247-26",
        "12.345.678/0001-96",
        "123456789012",
        "111.111.111-11",
        "---",
    ] {
        let reply = desk.put_profile(with(blank(), "document", typed)).await;
        assert_eq!(reply.problem(), (422, "validation"), "{typed}");
        assert_eq!(reply.field_errors()["document"], "invalid_document");
    }
}

#[tokio::test]
async fn campo_esquecido_e_recusado() {
    let desk = Desk::new().await;
    let filled = with(blank(), "phone", "(11) 98765-4321");
    assert_eq!(desk.put_profile(filled.clone()).await.body, filled);
    for field in blank().as_object().unwrap().keys() {
        let mut missing = blank();
        missing.as_object_mut().unwrap().remove(field);
        let reply = desk.put_profile(missing).await;
        assert_eq!(reply.problem(), (422, "validation"), "{field}");
    }
    let reply = desk.put_profile(with(blank(), "name", "Outra")).await;
    assert_eq!(reply.problem(), (422, "validation"), "campo a mais");
    assert_eq!(desk.profile().await, filled);
    assert_eq!(desk.put_profile(blank()).await.body, blank());
}

#[tokio::test]
async fn tamanhos() {
    let desk = Desk::new().await;
    for (field, max) in [("proposal_terms", 10_000), ("legal_name", 120)] {
        let limit = with(blank(), field, "é".repeat(max));
        assert_eq!(desk.put_profile(limit).await.status, StatusCode::OK);
        let over = with(blank(), field, "é".repeat(max + 1));
        let reply = desk.put_profile(over).await;
        assert_eq!(reply.field_errors()[field], "too_long");
    }
    for (field, value, code) in [
        ("email", "lume", "invalid_email"),
        ("phone", "123", "invalid_phone"),
        ("proposal_terms", "a\u{7}b", "invalid_characters"),
    ] {
        let reply = desk.put_profile(with(blank(), field, value)).await;
        assert_eq!(reply.field_errors()[field], code);
    }
}

#[tokio::test]
async fn so_quem_pode_muda() {
    let desk = Desk::new().await;
    for (role, status) in [("admin", 200), ("sales", 403), ("viewer", 403)] {
        let person = desk.app.joins(&desk.tenant, role).await;
        let read = desk.call_as(&person.session, Method::GET, PROFILE, None);
        assert_eq!(read.await.status, StatusCode::OK, "{role}");
        let write = desk.call_as(&person.session, Method::PUT, PROFILE, Some(blank()));
        assert_eq!(write.await.status, status, "{role}");
    }
}

#[tokio::test]
async fn perfil_e_auditoria_andam_juntos() {
    let desk = Desk::new().await;
    desk.app.db.break_audit().await;
    let broken = TestApp::with(|state| state.db = unaudited_pool()).await;
    let path = format!("/v1/t/{}{PROFILE}", desk.tenant.slug);
    let body = with(blank(), "legal_name", "Lume Ltda");
    let reply = broken
        .call(Method::PUT, &path, Some(body))
        .session(&desk.ana.session)
        .await;
    assert_eq!(reply.problem(), (500, "internal-error"));
    assert_eq!(desk.profile().await, blank());
}
