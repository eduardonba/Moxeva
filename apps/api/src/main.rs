use std::process::ExitCode;

/// Subcomandos:
/// - `serve` (padrão): inicia o servidor HTTP.
/// - `migrate [--create-db]`: aplica as migrations com a role dona das tabelas. Com a opção, cria o
///   banco antes, se ele não existir (testes de ponta a ponta).
/// - `seed-demo`: cria uma conta e uma empresa com dados de demonstração para experimentar o produto.
///   Só em desenvolvimento.
/// - `admin grant <e-mail> | revoke <e-mail> | list`: dá, tira ou lista o acesso à administração do
///   Moxeva, com a role dona das tabelas. É o único jeito: nenhuma rota faz isso.
/// - `healthcheck`: verifica a própria API (usado pelo healthcheck do container, que não tem curl).
/// - `openapi`: imprime a especificação OpenAPI em JSON.
#[tokio::main]
async fn main() -> ExitCode {
    // Só escolhem o subcomando: nenhuma decisão de segurança depende deles.
    // nosemgrep: rust.lang.security.args.args
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "serve".to_owned());

    let result = match command.as_str() {
        "serve" => api::cli::serve().await,
        "migrate" => api::cli::migrate(args.next().as_deref() == Some("--create-db")).await,
        "seed-demo" => api::cli::seed_demo().await,
        "admin" => api::cli::admin(args).await,
        "healthcheck" => api::cli::healthcheck().await,
        "openapi" => api::cli::print_openapi(),
        other => Err(format!(
            "comando desconhecido: {other} (use serve, migrate, seed-demo, admin, healthcheck ou \
             openapi)"
        )
        .into()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("erro: {error}");
            ExitCode::FAILURE
        }
    }
}
