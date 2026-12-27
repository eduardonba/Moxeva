//! Envio de e-mails: por SMTP, numa pasta local (desenvolvimento) ou em memória (testes).

mod smtp;
pub mod templates;

use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
};

use time::{OffsetDateTime, macros::format_description};

pub use smtp::{SmtpSettings, SmtpTls};

/// Mensagem pronta. Não implementa `Debug` porque o corpo leva links de uso único.
#[derive(Clone)]
pub struct Mail {
    pub kind: &'static str,
    pub to: String,
    pub subject: String,
    pub html: String,
    pub text: String,
}

/// Nenhuma variante leva o destinatário: o erro vai para o log.
#[derive(Debug, thiserror::Error)]
pub enum MailError {
    #[error("mensagem inválida")]
    Invalid,
    #[error("configuração de SMTP inválida")]
    Configuration,
    #[error("o servidor SMTP recusou a mensagem (código {0})")]
    Rejected(String),
    #[error("falha de comunicação com o servidor SMTP")]
    Connection,
    #[error("não foi possível gravar o e-mail: {0}")]
    File(std::io::ErrorKind),
}

#[derive(Clone)]
pub struct Mailer(Arc<Transport>);

enum Transport {
    File(PathBuf),
    Smtp(smtp::Smtp),
    Memory {
        sent: Mutex<Vec<Mail>>,
        /// Quantas entregas ainda falham.
        failures: Mutex<u32>,
    },
}

impl Mailer {
    /// Grava cada mensagem como `.html` em `dir`.
    pub fn file(dir: PathBuf) -> Self {
        Self(Arc::new(Transport::File(dir)))
    }

    pub fn smtp(settings: &SmtpSettings) -> Result<Self, MailError> {
        smtp::Smtp::new(settings).map(|smtp| Self(Arc::new(Transport::Smtp(smtp))))
    }

    pub fn memory() -> Self {
        Self::memory_failing(0)
    }

    fn memory_failing(failures: u32) -> Self {
        Self(Arc::new(Transport::Memory {
            sent: Mutex::default(),
            failures: Mutex::new(failures),
        }))
    }

    /// Em memória, com as `times` primeiras entregas falhando.
    #[cfg(test)]
    pub fn failing(times: u32) -> Self {
        Self::memory_failing(times)
    }

    pub async fn send(&self, mail: &Mail) -> Result<(), MailError> {
        match &*self.0 {
            Transport::File(dir) => write_file(dir, mail).await,
            Transport::Smtp(smtp) => smtp.send(mail).await,
            Transport::Memory { sent, failures } => {
                let mut failures = failures.lock().unwrap_or_else(PoisonError::into_inner);
                if *failures > 0 {
                    *failures -= 1;
                    return Err(MailError::Connection);
                }
                sent.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(mail.clone());
                Ok(())
            }
        }
    }

    /// Mensagens entregues. Só o transporte em memória guarda alguma.
    pub fn sent(&self) -> Vec<Mail> {
        match &*self.0 {
            Transport::Memory { sent, .. } => {
                sent.lock().unwrap_or_else(PoisonError::into_inner).clone()
            }
            Transport::File(_) | Transport::Smtp(_) => Vec::new(),
        }
    }
}

async fn write_file(dir: &Path, mail: &Mail) -> Result<(), MailError> {
    let io = |error: std::io::Error| MailError::File(error.kind());
    tokio::fs::create_dir_all(dir).await.map_err(io)?;
    let path = dir.join(file_name(mail, OffsetDateTime::now_utc()));
    tokio::fs::write(path, &mail.html).await.map_err(io)
}

/// `20261222-155300-123-signup-ana@x.com.html`. O endereço vem de fora: só passam caracteres que
/// não formam caminho.
fn file_name(mail: &Mail, now: OffsetDateTime) -> String {
    let stamp = now
        .format(format_description!(
            "[year][month][day]-[hour][minute][second]-[subsecond digits:3]"
        ))
        .unwrap_or_default();
    let address: String = mail
        .to
        .chars()
        .take(100)
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '@' | '.' | '-' | '_' | '+' => c,
            _ => '_',
        })
        .collect();
    format!("{stamp}-{}-{address}.html", mail.kind)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::macros::datetime;
    use uuid::Uuid;

    use super::{Mail, Mailer, file_name};

    fn mail(to: &str) -> Mail {
        Mail {
            kind: "signup",
            to: to.to_owned(),
            subject: "Assunto".to_owned(),
            html: "<p>olá</p>".to_owned(),
            text: "olá".to_owned(),
        }
    }

    #[test]
    fn nome_do_arquivo_e_seguro() {
        let name = file_name(
            &mail("../../a@x.com"),
            datetime!(2026-12-22 15:53:00.123 UTC),
        );
        assert_eq!(name, "20261222-155300-123-signup-.._.._a@x.com.html");
    }

    #[tokio::test]
    async fn arquivo_e_gravado_dentro_da_pasta() {
        // O nome é sorteado, e só este teste usa a pasta.
        // nosemgrep: rust.lang.security.temp-dir.temp-dir
        let dir = std::env::temp_dir().join(format!("moxeva-mail-{}", Uuid::now_v7().simple()));
        Mailer::file(dir.clone())
            .send(&mail("../../a@x.com"))
            .await
            .unwrap();
        let files: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(files.len(), 1);
        assert_eq!(std::fs::read_to_string(&files[0]).unwrap(), "<p>olá</p>");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
