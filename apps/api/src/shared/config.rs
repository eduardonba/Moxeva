//! Configuração lida do ambiente.
//!
//! Toda variável aceita a forma `NOME_FILE`, que aponta para um arquivo com o valor
//! (Docker secrets). Valores sensíveis ficam em [`Secret`], que nunca aparece em logs.

use std::{env, fmt, fs, net::SocketAddr, path::PathBuf, time::Duration};

use sqlx::postgres::PgConnectOptions;

use super::{
    mail::{SmtpSettings, SmtpTls},
    secret::Secret,
    token::Token,
};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("variável de ambiente obrigatória ausente: {0}")]
    Missing(&'static str),
    #[error("valor inválido em {var}: {reason}")]
    Invalid { var: &'static str, reason: String },
    #[error("gerador de números aleatórios indisponível")]
    NoRandomness,
    #[error("não foi possível ler {var}_FILE: {source}")]
    File {
        var: &'static str,
        source: std::io::Error,
    },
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
pub enum MailSettings {
    /// Grava as mensagens numa pasta local. Recusado em produção.
    File(PathBuf),
    Smtp(SmtpSettings),
}

#[derive(Clone, Debug)]
pub struct Config {
    pub environment: Environment,
    pub bind_addr: SocketAddr,
    /// Conexão com a role de runtime `app_user` (sem BYPASSRLS).
    pub database_url: Secret,
    pub db_max_connections: u32,
    /// Conexão da administração do Moxeva, com a role `app_admin`. Vazia, a área não existe.
    pub admin_database_url: Option<Secret>,
    pub log_format: LogFormat,
    pub request_timeout: Duration,
    /// Endereço público do app, sem barra no fim.
    pub app_origin: String,
    /// Chave do HMAC que protege os endereços IP na auditoria.
    pub audit_ip_key: Secret,
    /// Chave que refaz os links de proposta.
    pub share_link_key: Secret,
    /// Sorteada nesta execução, por faltar no ambiente. Nunca em produção.
    pub share_link_key_is_temporary: bool,
    pub mail: MailSettings,
}

const MIN_KEY_CHARS: usize = 32;

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::load(&Env(&|name| env::var(name).ok()))
    }

    fn load(env: &Env<'_>) -> Result<Self, ConfigError> {
        let environment = match env.optional("API_ENV")?.as_deref() {
            None | Some("development") => Environment::Development,
            Some("production") => Environment::Production,
            Some(other) => return Err(unexpected("API_ENV", "development ou production", other)),
        };
        let production = environment == Environment::Production;

        let log_format = match env.optional("API_LOG_FORMAT")?.as_deref() {
            None if production => LogFormat::Json,
            None | Some("pretty") => LogFormat::Pretty,
            Some("json") => LogFormat::Json,
            Some(other) => return Err(unexpected("API_LOG_FORMAT", "pretty ou json", other)),
        };

        let share_link_key = key(env, "SHARE_LINK_KEY", production)?;
        let share_link_key_is_temporary = share_link_key.is_none();

        Ok(Self {
            environment,
            bind_addr: env.bind_addr()?,
            database_url: env.required_secret("DATABASE_URL")?,
            db_max_connections: env.parse_or("DB_MAX_CONNECTIONS", 10)?,
            admin_database_url: admin_database_url(env, production)?,
            log_format,
            request_timeout: Duration::from_secs(env.parse_or("API_REQUEST_TIMEOUT_SECS", 15)?),
            app_origin: app_origin(env, production)?,
            audit_ip_key: or_random(key(env, "AUDIT_IP_KEY", production)?)?,
            share_link_key: or_random(share_link_key)?,
            share_link_key_is_temporary,
            mail: mail(env, production)?,
        })
    }
}

/// Endereço em que a API escuta (`API_BIND_ADDR`, padrão `127.0.0.1:8080`).
pub fn bind_addr() -> Result<SocketAddr, ConfigError> {
    Env(&|name| env::var(name).ok()).bind_addr()
}

/// Conexão usada apenas pelas migrations (role `app_owner`, dona das tabelas).
pub fn migration_database_url() -> Result<Secret, ConfigError> {
    Env(&|name| env::var(name).ok()).required_secret("MIGRATION_DATABASE_URL")
}

/// A administração enxerga todas as empresas: na internet, só com segundo fator (ADR-0020).
fn admin_database_url(env: &Env<'_>, production: bool) -> Result<Option<Secret>, ConfigError> {
    const VAR: &str = "ADMIN_DATABASE_URL";
    let Some(url) = env.optional(VAR)? else {
        return Ok(None);
    };
    if production {
        return Err(invalid(
            VAR,
            "a administração do Moxeva não funciona em produção sem o segundo fator de login, que \
             ainda não existe",
        ));
    }
    // O erro original repetiria um pedaço do endereço, que tem a senha.
    let options: PgConnectOptions = url
        .parse()
        .map_err(|_| invalid(VAR, "o endereço do banco não está no formato certo"))?;
    if options.get_username() != "app_admin" {
        return Err(invalid(VAR, "use a role app_admin, e nenhuma outra"));
    }
    Ok(Some(Secret::new(url)))
}

fn app_origin(env: &Env<'_>, production: bool) -> Result<String, ConfigError> {
    const VAR: &str = "PUBLIC_APP_ORIGIN";
    let origin = match env.optional(VAR)? {
        Some(origin) => origin,
        None if production => return Err(ConfigError::Missing(VAR)),
        None => "http://localhost:5173".to_owned(),
    };
    let host = match origin.strip_prefix("https://") {
        Some(host) => Some(host),
        None if production => return Err(invalid(VAR, "em produção, use https://")),
        None => origin.strip_prefix("http://"),
    };
    if host.is_none_or(|host| host.is_empty() || host.contains('/')) {
        return Err(invalid(VAR, "use só esquema e domínio, sem barra no fim"));
    }
    Ok(origin)
}

/// Chave secreta. Vazia, só fora de produção, se não foi definida.
fn key(env: &Env<'_>, var: &'static str, production: bool) -> Result<Option<Secret>, ConfigError> {
    match env.optional(var)? {
        Some(key) if key.len() < MIN_KEY_CHARS => {
            Err(invalid(var, "use pelo menos 32 caracteres aleatórios"))
        }
        Some(key) => Ok(Some(Secret::new(key))),
        None if production => Err(ConfigError::Missing(var)),
        None => Ok(None),
    }
}

/// Em desenvolvimento, uma chave por execução é suficiente.
fn or_random(key: Option<Secret>) -> Result<Secret, ConfigError> {
    key.map_or_else(
        || {
            Token::generate()
                .map(|token| Secret::new(token.expose()))
                .map_err(|_| ConfigError::NoRandomness)
        },
        Ok,
    )
}

fn mail(env: &Env<'_>, production: bool) -> Result<MailSettings, ConfigError> {
    const VAR: &str = "MAIL_TRANSPORT";
    match env.optional(VAR)?.as_deref() {
        Some("file") if production => Err(invalid(VAR, "file não é aceito em produção")),
        None if production => Err(ConfigError::Missing(VAR)),
        None | Some("file") => Ok(MailSettings::File(
            env.optional("MAIL_DIR")?
                .unwrap_or_else(|| ".mail".to_owned())
                .into(),
        )),
        Some("smtp") => smtp(env, production).map(MailSettings::Smtp),
        Some(other) => Err(unexpected(VAR, "file ou smtp", other)),
    }
}

fn smtp(env: &Env<'_>, production: bool) -> Result<SmtpSettings, ConfigError> {
    let (tls, default_port) = match env.optional("SMTP_TLS")?.as_deref() {
        None | Some("starttls") => (SmtpTls::StartTls, 587),
        Some("implicit") => (SmtpTls::Implicit, 465),
        Some("none") if production => {
            return Err(invalid("SMTP_TLS", "none não é aceito em produção"));
        }
        Some("none") => (SmtpTls::None, 1025),
        Some(other) => {
            return Err(unexpected("SMTP_TLS", "starttls, implicit ou none", other));
        }
    };
    let credentials = match env.optional("SMTP_USERNAME")? {
        Some(user) => Some((user, env.required_secret("SMTP_PASSWORD")?)),
        None => None,
    };
    Ok(SmtpSettings {
        host: env
            .optional("SMTP_HOST")?
            .ok_or(ConfigError::Missing("SMTP_HOST"))?,
        port: env.parse_or("SMTP_PORT", default_port)?,
        tls,
        credentials,
        from: env
            .optional("SMTP_FROM")?
            .ok_or(ConfigError::Missing("SMTP_FROM"))?,
    })
}

fn invalid(var: &'static str, reason: &str) -> ConfigError {
    ConfigError::Invalid {
        var,
        reason: reason.to_owned(),
    }
}

fn unexpected(var: &'static str, expected: &str, received: &str) -> ConfigError {
    invalid(var, &format!("esperado {expected}, recebido {received}"))
}

/// Fonte das variáveis. Nos testes é um mapa, para não alterar o ambiente do processo.
struct Env<'a>(&'a dyn Fn(&str) -> Option<String>);

impl Env<'_> {
    /// Lê `NOME` ou, se ausente, o conteúdo do arquivo indicado em `NOME_FILE`.
    fn optional(&self, var: &'static str) -> Result<Option<String>, ConfigError> {
        let read = |name: &str| (self.0)(name).filter(|value| !value.is_empty());
        if let Some(value) = read(var) {
            return Ok(Some(value));
        }
        read(&format!("{var}_FILE"))
            .map(|path| {
                fs::read_to_string(path)
                    .map(|content| content.trim().to_owned())
                    .map_err(|source| ConfigError::File { var, source })
            })
            .transpose()
    }

    fn required_secret(&self, var: &'static str) -> Result<Secret, ConfigError> {
        self.optional(var)?
            .map(Secret::new)
            .ok_or(ConfigError::Missing(var))
    }

    fn parse_or<T>(&self, var: &'static str, default: T) -> Result<T, ConfigError>
    where
        T: std::str::FromStr,
        T::Err: fmt::Display,
    {
        match self.optional(var)? {
            Some(raw) => raw
                .parse()
                .map_err(|error: T::Err| invalid(var, &error.to_string())),
            None => Ok(default),
        }
    }

    fn bind_addr(&self) -> Result<SocketAddr, ConfigError> {
        self.parse_or("API_BIND_ADDR", SocketAddr::from(([127, 0, 0, 1], 8080)))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Config, ConfigError, Env, Environment, MailSettings};

    const PRODUCTION: [(&str, &str); 8] = [
        ("API_ENV", "production"),
        ("DATABASE_URL", "postgres://x"),
        ("PUBLIC_APP_ORIGIN", "https://app.moxeva.example"),
        ("AUDIT_IP_KEY", "0123456789abcdef0123456789abcdef"),
        ("SHARE_LINK_KEY", "fedcba9876543210fedcba9876543210"),
        ("MAIL_TRANSPORT", "smtp"),
        ("SMTP_HOST", "smtp.example"),
        ("SMTP_FROM", "Moxeva <nao-responda@moxeva.example>"),
    ];

    /// Carrega `base` com algumas variáveis trocadas. Valor vazio equivale a ausente.
    fn load(base: &[(&str, &str)], changes: &[(&str, &str)]) -> Result<Config, ConfigError> {
        Config::load(&Env(&|name| {
            changes
                .iter()
                .chain(base)
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }))
    }

    #[test]
    fn desenvolvimento_precisa_so_do_banco() {
        let config = load(&[("DATABASE_URL", "postgres://x")], &[]).unwrap();
        assert_eq!(config.environment, Environment::Development);
        assert!(matches!(config.mail, MailSettings::File(dir) if dir.ends_with(".mail")));
    }

    #[test]
    fn chave_dos_links() {
        let config = load(&PRODUCTION, &[]).unwrap();
        assert!(!config.share_link_key_is_temporary);
        assert!(!format!("{config:?}").contains("fedcba"), "{config:?}");

        let without = || load(&[("DATABASE_URL", "postgres://x")], &[]).unwrap();
        assert!(without().share_link_key_is_temporary);
        let keys = [without(), without()].map(|config| config.share_link_key.expose().to_owned());
        assert_ne!(keys[0], keys[1]);
    }

    #[test]
    fn producao_recusa_configuracao_insegura() {
        assert!(load(&PRODUCTION, &[]).is_ok());
        for change in [
            ("AUDIT_IP_KEY", ""),
            ("AUDIT_IP_KEY", "curta"),
            ("SHARE_LINK_KEY", ""),
            ("SHARE_LINK_KEY", "fedcba9876543210fedcba987654321"),
            ("MAIL_TRANSPORT", ""),
            ("MAIL_TRANSPORT", "file"),
            ("SMTP_TLS", "none"),
            ("PUBLIC_APP_ORIGIN", ""),
            ("PUBLIC_APP_ORIGIN", "http://app.moxeva.example"),
            ("PUBLIC_APP_ORIGIN", "https://app.moxeva.example/"),
        ] {
            assert!(load(&PRODUCTION, &[change]).is_err(), "{change:?}");
        }
    }

    const ADMIN: (&str, &str) = (
        "ADMIN_DATABASE_URL",
        "postgres://app_admin:segredo%40@localhost/app",
    );

    #[test]
    fn producao_recusa_a_administracao() {
        let error = load(&PRODUCTION, &[ADMIN]).unwrap_err().to_string();
        assert!(error.contains("ADMIN_DATABASE_URL"), "{error}");
        assert!(error.contains("segundo fator"), "{error}");
        assert!(!error.contains("segredo"), "{error}");
    }

    #[test]
    fn administracao_so_com_a_role_dela() {
        let base = [("DATABASE_URL", "postgres://x")];
        assert!(load(&base, &[ADMIN]).unwrap().admin_database_url.is_some());
        for url in [
            "postgres://app_user:segredo@localhost/app",
            "postgres://app_owner:segredo@localhost/app",
            "postgres://postgres:segredo@localhost/app",
            "postgres://localhost/app",
            "postgres://app_admin:segredo@localhost/app?user=app_owner",
            "app_admin:segredo",
        ] {
            let error = load(&base, &[("ADMIN_DATABASE_URL", url)])
                .unwrap_err()
                .to_string();
            assert!(!error.contains("segredo"), "{error}");
        }
    }

    #[test]
    fn sem_a_configuracao_a_api_inicia() {
        let config = load(&PRODUCTION, &[("ADMIN_DATABASE_URL", "")]).unwrap();
        assert!(config.admin_database_url.is_none());
    }

    #[test]
    fn senha_do_smtp_e_exigida_junto_com_o_usuario() {
        let error = load(&PRODUCTION, &[("SMTP_USERNAME", "moxeva")]).unwrap_err();
        assert!(matches!(error, ConfigError::Missing("SMTP_PASSWORD")));
    }
}
