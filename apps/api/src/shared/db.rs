use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};

/// Intervalo entre as tentativas de abrir a primeira conexão.
const RETRY_AFTER: Duration = Duration::from_secs(2);

/// Cria o pool sem conectar imediatamente: a API sobe mesmo com o banco fora do ar
/// e o endpoint `/health/ready` informa a indisponibilidade.
pub fn connect_lazy(database_url: &str, max_connections: u32) -> Result<PgPool, sqlx::Error> {
    pool_options(max_connections).connect_lazy(database_url)
}

/// Uma conexão fica sempre pronta: depois de uma pausa, abrir outra pode demorar mais do que os
/// 3 segundos que uma requisição espera.
pub fn pool_options(max_connections: u32) -> PgPoolOptions {
    PgPoolOptions::new()
        .min_connections(1)
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(3))
        .idle_timeout(Some(Duration::from_secs(600)))
}

/// Abre a primeira conexão, insistindo até o banco responder. O pool só repõe uma conexão que já
/// existiu: sem isto, a primeira visita depois de iniciar é que esperaria por ela.
pub async fn open_first_connection(pool: &PgPool) {
    while let Err(error) = pool.acquire().await {
        tracing::warn!(%error, "o banco ainda não respondeu; tentando de novo");
        tokio::time::sleep(RETRY_AFTER).await;
    }
}
