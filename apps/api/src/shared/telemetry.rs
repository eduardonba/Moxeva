use tracing_subscriber::{EnvFilter, fmt, prelude::*};

use super::config::LogFormat;

/// Logs estruturados. Nível controlado por `RUST_LOG` (padrão `info`).
/// Nunca registrar senhas, cookies, tokens ou secrets (ver docs/security).
pub fn init(format: LogFormat) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let registry = tracing_subscriber::registry().with(filter);
    match format {
        LogFormat::Json => registry
            .with(fmt::layer().json().flatten_event(true))
            .init(),
        LogFormat::Pretty => registry.with(fmt::layer()).init(),
    }
}
