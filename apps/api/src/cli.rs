//! Implementação dos subcomandos do binário.

use std::time::Duration;

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::{
    app::{AppState, RouterOptions, build_router},
    openapi,
    shared::{
        config::{self, Config, Environment},
        db, telemetry,
    },
};

pub type CliResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

pub async fn serve() -> CliResult {
    let config = Config::from_env()?;
    telemetry::init(config.log_format);

    let pool = db::connect_lazy(config.database_url.expose(), config.db_max_connections)?;
    let router = build_router(
        AppState { db: pool },
        &RouterOptions {
            expose_docs: config.environment == Environment::Development,
            request_timeout: config.request_timeout,
        },
    );

    let listener = TcpListener::bind(config.bind_addr).await?;
    tracing::info!(addr = %config.bind_addr, environment = ?config.environment, "API iniciada");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    tracing::info!("API encerrada");
    Ok(())
}

pub async fn migrate() -> CliResult {
    let url = config::migration_database_url()?;
    let pool = db::connect_lazy(url.expose(), 1)?;
    sqlx::migrate!("../../database/migrations")
        .run(&pool)
        .await?;
    println!("migrations aplicadas");
    Ok(())
}

/// Faz `GET /health/live` na própria API. Sai com erro se a resposta não for 200.
pub async fn healthcheck() -> CliResult {
    let mut addr = config::bind_addr()?;
    if addr.ip().is_unspecified() {
        addr.set_ip(std::net::Ipv4Addr::LOCALHOST.into());
    }
    let check = async {
        let mut stream = TcpStream::connect(addr).await?;
        stream
            .write_all(b"GET /health/live HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await?;
        Ok::<_, std::io::Error>(response)
    };
    let response = tokio::time::timeout(Duration::from_secs(3), check).await??;
    if response.starts_with(b"HTTP/1.1 200") {
        Ok(())
    } else {
        Err("a API respondeu com status diferente de 200".into())
    }
}

pub fn print_openapi() -> CliResult {
    println!("{}", openapi::spec().to_pretty_json()?);
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %error, "falha ao escutar Ctrl+C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => tracing::error!(error = %error, "falha ao escutar SIGTERM"),
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
