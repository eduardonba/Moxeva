use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};

/// Cria o pool sem conectar imediatamente: a API sobe mesmo com o banco fora do ar
/// e o endpoint `/health/ready` informa a indisponibilidade.
pub fn connect_lazy(database_url: &str, max_connections: u32) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(3))
        .idle_timeout(Some(Duration::from_secs(600)))
        .connect_lazy(database_url)
}
