//! Conta de demonstração para desenvolvimento.
use std::process::Command;

use api::{app::Settings, cli, shared::secret::Secret};
use axum::http::StatusCode;

use crate::common::{
    app::{AUDIT_IP_KEY, ORIGIN, SHARE_LINK_KEY, TestApp},
    unique_email,
};

fn settings() -> Settings {
    Settings {
        app_origin: ORIGIN.into(),
        audit_ip_key: Secret::new(AUDIT_IP_KEY),
        share_link_key: Secret::new(SHARE_LINK_KEY),
    }
}

#[tokio::test]
async fn cria_conta_e_empresa_de_demonstracao() {
    let app = TestApp::new().await;
    let email = unique_email("demo");
    let password = cli::seed(&settings(), &app.db.app, &email).await.unwrap();
    assert_eq!(password.expose().len(), 24);
    let session = app.login(&email, password.expose()).await;
    let me = app.get("/v1/me").session(&session).await;
    let tenants = me.body["tenants"].as_array().unwrap();
    assert_eq!(tenants.len(), 1, "{:?}", me.body);
    assert_eq!(tenants[0]["name"], "Empresa de demonstração");
    assert_eq!(tenants[0]["role"], "owner");
}

#[tokio::test]
async fn rodar_de_novo_nao_muda_nada() {
    let app = TestApp::new().await;
    let email = unique_email("demo");
    let password = cli::seed(&settings(), &app.db.app, &email).await.unwrap();
    let error = cli::seed(&settings(), &app.db.app, &email)
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("Esqueci minha senha"), "{error}");
    let session = app.login(&email, password.expose()).await;
    let me = app.get("/v1/me").session(&session).await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["tenants"].as_array().unwrap().len(), 1);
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
