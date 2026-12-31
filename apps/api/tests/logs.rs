//! Nenhum segredo nem dado pessoal digitado pode aparecer nos logs, nem no nível mais detalhado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "api/common/mod.rs"]
mod common;

use std::{
    io::Write,
    sync::{Arc, Mutex},
};

use api::shared::token::Token;
use axum::http::{Method, StatusCode};
use common::{
    app::{PASSWORD, SHARE_LINK_KEY, TestApp},
    unique_email,
};
use serde_json::json;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Fica sozinho neste arquivo porque captura os logs do processo inteiro.
#[tokio::test]
async fn logs_nao_contem_segredos() {
    let captured = Captured::default();
    let writer = captured.clone();
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .init();

    let app = TestApp::new().await;
    let (email, unknown) = (unique_email("ana"), unique_email("desconhecida"));
    let new_password = "outra frase bem longa";
    app.post("/v1/auth/signup", json!({ "email": email })).await;
    let signup_link = app.last_link(&email).await;
    let body = json!({ "token": signup_link, "name": "Ana Sigilosa", "password": PASSWORD });
    let first = app.post("/v1/auth/signup/complete", body).await.session();
    for (email, password) in [(&email, "senha errada"), (&unknown, PASSWORD)] {
        let body = json!({ "email": email, "password": password });
        app.post("/v1/auth/login", body).await;
    }
    // Corpo recusado pelo serde: a mensagem de erro dele cita o valor recebido.
    let malformed = json!({ "email": email, "password": { "valor": PASSWORD } });
    app.post("/v1/auth/login", malformed).await;
    let second = app.login(&email, PASSWORD).await;
    app.post("/v1/auth/password-reset", json!({ "email": email }))
        .await;
    let reset_link = app.last_link(&email).await;
    let body = json!({ "current_password": PASSWORD, "new_password": new_password });
    let third = app
        .call(Method::PUT, "/v1/me/password", Some(body))
        .session(&second)
        .await
        .session();
    let body = json!({ "name": "Ateliê Sigiloso" });
    let created = app.post("/v1/tenants", body).session(&third).await;
    let fourth = created.session();
    let path = format!("/v1/t/{}", created.body["slug"].as_str().unwrap());
    let body = json!({ "name": "Oficina Sigilosa" });
    let renamed = app
        .call(Method::PATCH, &path, Some(body))
        .session(&fourth)
        .await;
    assert_eq!(renamed.status, StatusCode::OK, "{:?}", renamed.body);

    // Dois convites: um cria a conta e o outro é aceito por quem já tem uma. Não cabem no Grátis.
    let changed = app
        .call(
            Method::PUT,
            &format!("{path}/subscription"),
            Some(json!({ "plan": "team" })),
        )
        .session(&fourth)
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{:?}", changed.body);
    let (guest, member) = (unique_email("convidada"), unique_email("socia"));
    app.create_user(&member, PASSWORD).await;
    let mut invited = Vec::new();
    for email in [&guest, &member] {
        let body = json!({ "email": email, "role": "viewer" });
        let sent = app
            .post(&format!("{path}/invitations"), body)
            .session(&fourth)
            .await;
        assert_eq!(sent.status, StatusCode::CREATED, "{:?}", sent.body);
        invited.push(app.last_link(email).await);
    }
    let body = json!({ "token": invited[0] });
    let opened = app.post("/v1/invitations/inspect", body).await;
    assert_eq!(opened.status, StatusCode::OK, "{:?}", opened.body);
    let body = json!({ "token": invited[0], "name": "Bia Sigilosa", "password": new_password });
    let joined = app.post("/v1/invitations/signup", body).await;
    assert_eq!(joined.status, StatusCode::CREATED, "{:?}", joined.body);
    let session = app.login(&member, PASSWORD).await;
    let accepted = app
        .post("/v1/invitations/accept", json!({ "token": invited[1] }))
        .session(&session)
        .await;
    assert_eq!(accepted.status, StatusCode::OK, "{:?}", accepted.body);
    // Um cliente de verdade e uma busca pelo documento dele, que viaja no endereço.
    let body = json!({
        "kind": "person", "name": "Cliente Sigiloso", "document": "529.982.247-25",
        "email": "cliente.sigiloso@teste.example", "phone": "(11) 98765-4321",
        "address": null, "notes": "Anotação sigilosa",
    });
    let customers = format!("{path}/customers");
    let added = app.post(&customers, body).session(&fourth).await;
    let found = app
        .get(&format!("{customers}?q=52998224725"))
        .session(&fourth)
        .await;
    assert_eq!(added.status, StatusCode::CREATED, "{:?}", added.body);
    assert_eq!(found.body["total"], 1, "{:?}", found.body);
    // Duas propostas pelo ciclo inteiro: enviar, copiar, trocar, abrir, ver e responder.
    let mut shared = Vec::new();
    for (decision, note) in [
        ("approved", serde_json::Value::Null),
        ("rejected", json!("Motivo sigiloso")),
    ] {
        let call = |method: Method, rest: String, body: Option<serde_json::Value>| {
            app.call(method, &format!("{path}{rest}"), body)
                .session(&fourth)
        };
        let body = json!({ "customer_id": added.body["id"], "title": "Título sigiloso" });
        let budget = call(Method::POST, "/budgets".into(), Some(body)).await.body;
        let one = format!("/budgets/{}", budget["id"].as_str().unwrap());
        let body = json!({ "revision": 1, "budget": {
            "customer_id": added.body["id"], "title": "Título sigiloso", "notes": null,
            "valid_until": "2999-01-01", "discount": null,
            "items": [{
                "catalog_item_id": null, "name": "Item sigiloso", "description": null,
                "unit": "un", "quantity": "1", "unit_price": "7345.67", "discount": null,
            }],
        } });
        let saved = call(Method::PUT, one.clone(), Some(body)).await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        let draft = call(Method::POST, format!("{one}/proposals"), None).await;
        assert_eq!(draft.status, StatusCode::CREATED, "{:?}", draft.body);
        let one = format!("/proposals/{}", draft.body["id"].as_str().unwrap());
        let today: String = sqlx::query_scalar("SELECT app_today()::text")
            .fetch_one(&app.db.app)
            .await
            .unwrap();
        let body = json!({ "revision": 1, "proposal": {
            "title": "Título sigiloso", "intro": "Apresentação sigilosa", "terms": null,
            "valid_until": today,
        } });
        let saved = call(Method::PUT, one.clone(), Some(body)).await;
        assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
        let body = json!({ "revision": 2, "budget_revision": 2 });
        let link = format!("{one}/link");
        for reply in [
            call(Method::POST, format!("{one}/send"), Some(body)).await,
            call(Method::GET, link.clone(), None).await,
            call(Method::POST, link, None).await,
        ] {
            assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
            let url = reply.body["url"].as_str().unwrap();
            shared.push(url.rsplit('/').next().unwrap().to_owned());
        }
        let token = json!(shared.last());
        let body = json!({ "token": token });
        for (action, status) in [("open", 200), ("viewed", 204)] {
            let reply = app
                .post(&format!("/v1/public/proposals/{action}"), body.clone())
                .await;
            assert_eq!(reply.status, status, "{:?}", reply.body);
        }
        let body = json!({
            "token": token, "decision": decision, "name": "Cliente Assinante", "note": note,
        });
        let reply = app.post("/v1/public/proposals/answer", body).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    }
    invited.extend(shared);
    let hashes: Vec<String> = invited
        .iter()
        .map(|link| {
            let hash = Token::parse(link).unwrap().hash();
            hash.iter().map(|byte| format!("{byte:02x}")).collect()
        })
        .collect();
    app.state.background.idle().await;

    let logs = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert!(logs.contains("e-mail enviado"), "a captura não funcionou");
    assert!(
        logs.contains(&customers),
        "o caminho deixou de ir para o log"
    );
    // Os números são longos de propósito: um curto aparece, por acaso, no horário ou na duração.
    for secret in [
        PASSWORD,
        "senha errada",
        new_password,
        &signup_link,
        &reset_link,
        &first,
        &second,
        &third,
        &fourth,
        &email,
        &unknown,
        &guest,
        &member,
        &joined.session(),
        &session,
        &accepted.session(),
        "Bia Sigilosa",
        "Ana Sigilosa",
        "Ateliê Sigiloso",
        "Oficina Sigilosa",
        "Cliente Sigiloso",
        "cliente.sigiloso",
        "529.982.247-25",
        "52998224725",
        "98765-4321",
        "987654321",
        "Anotação sigilosa",
        SHARE_LINK_KEY,
        "/p/",
        "Cliente Assinante",
        "Motivo sigiloso",
        "Título sigiloso",
        "Item sigiloso",
        "Apresentação sigilosa",
        "7345.67",
    ]
    .into_iter()
    .chain(invited.iter().chain(&hashes).map(String::as_str))
    {
        let line = logs.lines().find(|line| line.contains(secret));
        assert_eq!(line, None, "vazou: {secret}");
    }
}
