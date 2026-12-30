//! Conta de demonstração para desenvolvimento.
use std::process::Command;

use api::demo;
use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::common::{app::TestApp, unique_email};

const MARK: &str = "(demonstração)";

/// Todo texto que a tela mostra como nome de cliente, de item ou título.
fn names(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Array(values) => values.iter().for_each(|value| names(value, found)),
        Value::Object(fields) => {
            for (field, value) in fields {
                match value.as_str() {
                    Some(name) if field == "name" || field == "title" => found.push(name.into()),
                    _ => names(value, found),
                }
            }
        }
        _ => {}
    }
}

#[tokio::test]
async fn cria_conta_e_empresa_de_demonstracao() {
    let app = TestApp::new().await;
    let email = unique_email("demo");
    let password = demo::seed(&app.state, &email).await.unwrap();
    assert_eq!(password.expose().len(), 24);
    let session = app.login(&email, password.expose()).await;
    let me = app.get("/v1/me").session(&session).await;
    let tenants = me.body["tenants"].as_array().unwrap();
    assert_eq!(tenants.len(), 1, "{:?}", me.body);
    assert_eq!(tenants[0]["name"], "Empresa de demonstração");
    assert_eq!(tenants[0]["role"], "owner");
    // A sessão que montou os dados não fica aberta.
    let sessions = app.get("/v1/me/sessions").session(&session).await;
    assert_eq!(
        sessions.body.as_array().unwrap().len(),
        1,
        "{:?}",
        sessions.body
    );
}

#[tokio::test]
async fn demonstracao_tem_dados_identificados() {
    let app = TestApp::new().await;
    let email = unique_email("demo");
    let password = demo::seed(&app.state, &email).await.unwrap();
    let session = app.login(&email, password.expose()).await;
    let me = app.get("/v1/me").session(&session).await;
    let slug = me.body["tenants"][0]["slug"].as_str().unwrap();
    let read = async |rest: &str| {
        let reply = app
            .get(&format!("/v1/t/{slug}{rest}"))
            .session(&session)
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{rest}: {:?}", reply.body);
        reply.body
    };

    let mut found = Vec::new();
    for (rest, total) in [
        ("/customers", 4),
        ("/catalog", 6),
        ("/budgets", 6),
        ("/proposals", 5),
    ] {
        let page = read(rest).await;
        assert_eq!(page["total"], total, "{rest}: {page:?}");
        names(&page, &mut found);
    }
    let budgets = read("/budgets").await;
    let mut states: Vec<_> = Vec::new();
    for budget in budgets["items"].as_array().unwrap() {
        states.push(budget["state"].as_str().unwrap_or("none").to_owned());
        let details = read(&format!("/budgets/{}", budget["id"].as_str().unwrap())).await;
        assert!(!details["items"].as_array().unwrap().is_empty());
        names(&details["items"], &mut found);
        names(&details["customer"], &mut found);
    }
    states.sort();
    assert_eq!(
        states,
        ["approved", "draft", "none", "rejected", "sent", "viewed"]
    );
    assert!(found.len() > 30, "{found:?}");
    for name in &found {
        assert!(name.ends_with(MARK), "{name}");
    }

    // Cabe no plano em que toda empresa nasce.
    let subscription = read("/subscription").await;
    assert_eq!(subscription["plan"]["key"], "free");
    assert_eq!(
        subscription["usage"],
        json!({ "members": 1, "customers": 4, "proposals": 4 })
    );

    let dashboard = read("/dashboard").await;
    assert_eq!(dashboard["conversion"], 50, "{dashboard:?}");
    app.state.background.idle().await;
    assert!(app.state.mailer.sent().is_empty());
}

#[tokio::test]
async fn rodar_de_novo_nao_muda_nada() {
    let app = TestApp::new().await;
    let email = unique_email("demo");
    let password = demo::seed(&app.state, &email).await.unwrap();
    let error = demo::seed(&app.state, &email)
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("Esqueci minha senha"), "{error}");
    let session = app.login(&email, password.expose()).await;
    let me = app.get("/v1/me").session(&session).await;
    assert_eq!(me.status, StatusCode::OK);
    let tenants = me.body["tenants"].as_array().unwrap();
    assert_eq!(tenants.len(), 1);
    let budgets = format!("/v1/t/{}/budgets", tenants[0]["slug"].as_str().unwrap());
    let budgets = app.get(&budgets).session(&session).await;
    assert_eq!(budgets.body["total"], 6, "{:?}", budgets.body);
}

/// A configuração é válida e nada escuta na porta do banco: se o comando tentasse conectar, o erro
/// seria outro.
#[test]
fn so_roda_em_desenvolvimento() {
    let output = Command::new(env!("CARGO_BIN_EXE_api"))
        .arg("seed-demo")
        .envs([
            ("API_ENV", "production"),
            ("DATABASE_URL", "postgres://ninguem@127.0.0.1:1/nada"),
            ("PUBLIC_APP_ORIGIN", "https://app.moxeva.example"),
            ("AUDIT_IP_KEY", "chave-so-de-teste-com-32-caracteres"),
            ("SHARE_LINK_KEY", "outra-chave-de-teste-com-32-caracteres"),
            ("MAIL_TRANSPORT", "smtp"),
            ("SMTP_HOST", "smtp.example"),
            ("SMTP_FROM", "Moxeva <nao-responda@moxeva.example>"),
            ("SMTP_TLS", "starttls"),
        ])
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(error.contains("só existe em desenvolvimento"), "{error}");
}
