//! Implementação dos subcomandos do binário.

use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use sqlx::{PgPool, migrate::MigrateDatabase};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::{
    app::{AppState, RouterOptions, Settings, build_router},
    demo,
    modules::{
        auth::{password::Passwords, session},
        platform::command,
    },
    openapi,
    shared::{
        background::Background,
        config::{self, Config, Environment, MailSettings},
        db,
        mail::Mailer,
        pdf::PdfQueue,
        rate_limit::RateLimiter,
        telemetry,
    },
};

/// Cada hash de senha usa 46 MiB: o teto limita a memória que o login consegue ocupar.
const MAX_PARALLEL_HASHES: usize = 4;
const HASH_WAIT: Duration = Duration::from_secs(5);
/// Cada PDF ocupa um núcleo até acabar.
const MAX_PARALLEL_PDFS: usize = 2;
const PDF_WAIT: Duration = Duration::from_secs(5);
/// Contadores guardados por limite de tentativas.
const MAX_COUNTERS_PER_LIMIT: usize = 10_000;
const MAX_BACKGROUND_TASKS: usize = 256;
const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);
/// O domínio `.example` não existe: nenhum e-mail sai para ele.
const DEMO_EMAIL: &str = "demo@moxeva.example";
const DEMO_CONNECTIONS: u32 = 2;
/// Uma pessoa só usa a administração.
const ADMIN_CONNECTIONS: u32 = 2;

pub type CliResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

pub async fn serve() -> CliResult {
    let config = Config::from_env()?;
    telemetry::init(config.log_format);

    if config.share_link_key_is_temporary {
        tracing::warn!(
            "sem SHARE_LINK_KEY: os links de proposta criados agora não poderão ser copiados depois \
             de reiniciar"
        );
    }
    let pool = db::connect_lazy(config.database_url.expose(), config.db_max_connections)?;
    let state = state(&config, pool.clone(), mailer(&config.mail)?)?;
    if let Some(admin) = state.admin.clone() {
        tokio::spawn(async move { report_admin(&admin).await });
    }
    let limiter = Arc::clone(&state.limiter);
    let background = state.background.clone();
    let router = build_router(
        state,
        &RouterOptions {
            expose_docs: config.environment == Environment::Development,
            request_timeout: config.request_timeout,
        },
    );

    let listener = TcpListener::bind(config.bind_addr).await?;
    tracing::info!(addr = %config.bind_addr, environment = ?config.environment, "API iniciada");
    let sweeper = tokio::spawn(sweep_every_minute(limiter));
    let cleaner = tokio::spawn(async move {
        db::open_ready_connections(&pool).await;
        clean_every_hour(pool).await;
    });
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    sweeper.abort();
    cleaner.abort();
    if tokio::time::timeout(SHUTDOWN_GRACE, background.idle())
        .await
        .is_err()
    {
        tracing::warn!("API encerrada com tarefas de fundo pendentes");
    }
    tracing::info!("API encerrada");
    Ok(())
}

fn state(
    config: &Config,
    db: PgPool,
    mailer: Mailer,
) -> Result<AppState, Box<dyn std::error::Error + Send + Sync>> {
    let admin = config
        .admin_database_url
        .as_ref()
        .map(|url| db::connect_lazy(url.expose(), ADMIN_CONNECTIONS))
        .transpose()?;
    Ok(AppState {
        db,
        admin,
        passwords: Passwords::new(MAX_PARALLEL_HASHES, HASH_WAIT)?,
        limiter: Arc::new(RateLimiter::new(MAX_COUNTERS_PER_LIMIT)),
        mailer,
        background: Background::new(MAX_BACKGROUND_TASKS),
        pdf: PdfQueue::new(MAX_PARALLEL_PDFS, PDF_WAIT),
        settings: Arc::new(Settings {
            app_origin: config.app_origin.as_str().into(),
            audit_ip_key: config.audit_ip_key.clone(),
            share_link_key: config.share_link_key.clone(),
        }),
    })
}

/// Diz no log se a administração vai abrir. Uma falha não derruba a API: a área só responde como
/// se não existisse.
async fn report_admin(admin: &PgPool) {
    match admin.acquire().await {
        Ok(_) => tracing::info!("administração do Moxeva ligada"),
        Err(error) => tracing::error!(
            %error,
            "administração do Moxeva sem banco: /admin responde como página inexistente. Confira \
             a senha em ADMIN_DATABASE_URL"
        ),
    }
}

fn mailer(settings: &MailSettings) -> Result<Mailer, Box<dyn std::error::Error + Send + Sync>> {
    match settings {
        MailSettings::File(dir) => {
            tracing::info!(dir = %dir.display(), "e-mails gravados em pasta local");
            Ok(Mailer::file(dir.clone()))
        }
        MailSettings::Smtp(smtp) => Ok(Mailer::smtp(smtp)?),
    }
}

async fn sweep_every_minute(limiter: Arc<RateLimiter>) {
    let mut ticks = tokio::time::interval(Duration::from_secs(60));
    loop {
        ticks.tick().await;
        limiter.sweep();
    }
}

/// Apaga sessões e links vencidos. Uma falha espera a próxima hora: eles já não valem nada.
async fn clean_every_hour(db: PgPool) {
    let mut ticks = tokio::time::interval(Duration::from_secs(60 * 60));
    loop {
        ticks.tick().await;
        match session::cleanup(&db).await {
            Ok(removed) => tracing::debug!(removed, "sessões e links vencidos apagados"),
            Err(error) => tracing::warn!(%error, "falha ao apagar sessões e links vencidos"),
        }
    }
}

pub async fn migrate(create_database: bool) -> CliResult {
    let url = config::migration_database_url()?;
    if create_database && !sqlx::Postgres::database_exists(url.expose()).await? {
        sqlx::Postgres::create_database(url.expose()).await?;
        println!("banco criado");
    }
    let pool = db::connect_lazy(url.expose(), 1)?;
    sqlx::migrate!("../../database/migrations")
        .run(&pool)
        .await?;
    println!("migrations aplicadas");
    Ok(())
}

/// Cria a conta de demonstração e mostra a senha uma vez, no terminal.
pub async fn seed_demo() -> CliResult {
    let config = Config::from_env()?;
    if config.environment != Environment::Development {
        return Err("a conta de demonstração só existe em desenvolvimento".into());
    }
    let pool = db::connect_lazy(config.database_url.expose(), DEMO_CONNECTIONS)?;
    let password = demo::seed(&state(&config, pool, Mailer::memory())?, DEMO_EMAIL).await?;
    println!("conta de demonstração criada");
    println!("  e-mail: {DEMO_EMAIL}");
    println!("  senha:  {}", password.expose());
    Ok(())
}

/// Dá, tira ou lista o acesso à administração do Moxeva.
pub async fn admin(mut args: impl Iterator<Item = String>) -> CliResult {
    const USAGE: &str = "use: admin grant <e-mail>, admin revoke <e-mail> ou admin list";
    let (action, email, extra) = (args.next(), args.next(), args.next());
    let url = config::migration_database_url()?;
    let pool = db::connect_lazy(url.expose(), 1)?;
    match (action.as_deref(), email, extra) {
        (Some("grant"), Some(email), None) => {
            if command::grant(&pool, &email).await? {
                println!("{email} agora administra o Moxeva");
            } else {
                println!("{email} já administrava o Moxeva; nada mudou");
            }
        }
        (Some("revoke"), Some(email), None) => {
            if command::revoke(&pool, &email).await? {
                println!("{email} não administra mais o Moxeva");
            } else {
                println!("{email} não administrava o Moxeva; nada mudou");
            }
        }
        (Some("list"), None, None) => {
            let admins = command::list(&pool).await?;
            if admins.is_empty() {
                println!("ninguém administra o Moxeva");
            }
            for admin in admins {
                println!("{} ({}), desde {}", admin.email, admin.name, admin.since);
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

/// Faz `GET /health/live` na própria API. Sai com erro se a resposta não for 200.
pub async fn healthcheck() -> CliResult {
    let mut addr = config::bind_addr()?;
    if addr.ip().is_unspecified() {
        addr.set_ip(Ipv4Addr::LOCALHOST.into());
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
