//! Configuração lida do ambiente.
//!
//! Toda variável sensível aceita a forma `NOME_FILE`, que aponta para um arquivo
//! com o valor (Docker secrets). Valores sensíveis ficam em [`Secret`], que nunca
//! aparece em logs ou em `Debug`.

use std::{env, fmt, fs, net::SocketAddr, time::Duration};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("variável de ambiente obrigatória ausente: {0}")]
    Missing(&'static str),
    #[error("valor inválido em {var}: {reason}")]
    Invalid { var: &'static str, reason: String },
    #[error("não foi possível ler {var}_FILE: {source}")]
    File {
        var: &'static str,
        source: std::io::Error,
    },
}

/// Valor sensível: o conteúdo nunca é exibido em `Debug`.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([REDACTED])")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Development,
    Production,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub environment: Environment,
    pub bind_addr: SocketAddr,
    /// Conexão com a role de runtime `app_user` (sem BYPASSRLS).
    pub database_url: Secret,
    pub db_max_connections: u32,
    pub log_format: LogFormat,
    pub request_timeout: Duration,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let environment = match optional("API_ENV")?.as_deref() {
            None | Some("development") => Environment::Development,
            Some("production") => Environment::Production,
            Some(other) => {
                return Err(invalid(
                    "API_ENV",
                    format!("esperado development ou production, recebido {other}"),
                ));
            }
        };

        let log_format = match optional("API_LOG_FORMAT")?.as_deref() {
            None if environment == Environment::Production => LogFormat::Json,
            None | Some("pretty") => LogFormat::Pretty,
            Some("json") => LogFormat::Json,
            Some(other) => {
                return Err(invalid(
                    "API_LOG_FORMAT",
                    format!("esperado pretty ou json, recebido {other}"),
                ));
            }
        };

        Ok(Self {
            environment,
            bind_addr: bind_addr()?,
            database_url: required_secret("DATABASE_URL")?,
            db_max_connections: parse_or("DB_MAX_CONNECTIONS", 10)?,
            log_format,
            request_timeout: Duration::from_secs(parse_or("API_REQUEST_TIMEOUT_SECS", 15)?),
        })
    }
}

/// Endereço em que a API escuta (`API_BIND_ADDR`, padrão `127.0.0.1:8080`).
pub fn bind_addr() -> Result<SocketAddr, ConfigError> {
    optional("API_BIND_ADDR")?
        .unwrap_or_else(|| "127.0.0.1:8080".to_owned())
        .parse()
        .map_err(|error| invalid("API_BIND_ADDR", format!("{error}")))
}

/// Conexão usada apenas pelas migrations (role `app_owner`, dona das tabelas).
pub fn migration_database_url() -> Result<Secret, ConfigError> {
    required_secret("MIGRATION_DATABASE_URL")
}

fn invalid(var: &'static str, reason: String) -> ConfigError {
    ConfigError::Invalid { var, reason }
}

/// Lê `NOME` ou, se ausente, o conteúdo do arquivo indicado em `NOME_FILE`.
fn optional(var: &'static str) -> Result<Option<String>, ConfigError> {
    if let Some(value) = env::var(var).ok().filter(|value| !value.is_empty()) {
        return Ok(Some(value));
    }
    match env::var(format!("{var}_FILE"))
        .ok()
        .filter(|path| !path.is_empty())
    {
        Some(path) => fs::read_to_string(path)
            .map(|content| Some(content.trim().to_owned()))
            .map_err(|source| ConfigError::File { var, source }),
        None => Ok(None),
    }
}

fn required_secret(var: &'static str) -> Result<Secret, ConfigError> {
    optional(var)?.map(Secret).ok_or(ConfigError::Missing(var))
}

fn parse_or<T>(var: &'static str, default: T) -> Result<T, ConfigError>
where
    T: std::str::FromStr,
    T::Err: fmt::Display,
{
    match optional(var)? {
        Some(raw) => raw
            .parse()
            .map_err(|error| invalid(var, format!("{error}"))),
        None => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use super::Secret;

    #[test]
    fn secret_nao_aparece_no_debug() {
        let secret = Secret("postgres://app_user:senha@localhost/app".to_owned());
        let printed = format!("{secret:?}");
        assert!(!printed.contains("senha"));
        assert_eq!(printed, "Secret([REDACTED])");
    }
}
