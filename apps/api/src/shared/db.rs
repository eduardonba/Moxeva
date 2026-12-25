use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};

/// Conexões que ficam sempre abertas. Uma página faz até dois pedidos ao mesmo tempo, e abrir uma
/// conexão na hora pode demorar mais do que os 3 segundos que uma requisição espera.
const READY_CONNECTIONS: u32 = 4;
/// Intervalo entre as tentativas de abrir as conexões ao iniciar.
const RETRY_AFTER: Duration = Duration::from_secs(2);

/// Cria o pool sem conectar imediatamente: a API sobe mesmo com o banco fora do ar
/// e o endpoint `/health/ready` informa a indisponibilidade.
pub fn connect_lazy(database_url: &str, max_connections: u32) -> Result<PgPool, sqlx::Error> {
    pool_options(max_connections).connect_lazy(database_url)
}

/// Depois de uma pausa, só as conexões que passam de `READY_CONNECTIONS` se fecham.
pub fn pool_options(max_connections: u32) -> PgPoolOptions {
    PgPoolOptions::new()
        .min_connections(READY_CONNECTIONS.min(max_connections))
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(3))
        .idle_timeout(Some(Duration::from_secs(600)))
}

/// Abre as conexões que ficam prontas, insistindo até o banco responder. O pool só repõe conexões
/// que já existiram: sem isto, as primeiras visitas depois de iniciar é que esperariam por elas.
pub async fn open_ready_connections(pool: &PgPool) {
    let wanted = pool.options().get_min_connections() as usize;
    // Enquanto uma está na lista, o pool precisa abrir outra para o próximo pedido.
    let mut ready = Vec::with_capacity(wanted);
    while ready.len() < wanted {
        match pool.acquire().await {
            Ok(connection) => ready.push(connection),
            Err(error) => {
                ready.clear();
                tracing::warn!(%error, "o banco ainda não respondeu; tentando de novo");
                tokio::time::sleep(RETRY_AFTER).await;
            }
        }
    }
}
