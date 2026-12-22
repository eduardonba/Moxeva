//! Transporte SMTP.

use std::time::Duration;

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, MultiPart},
    transport::smtp::{
        authentication::Credentials,
        client::{Tls, TlsParameters},
    },
};

use super::{Mail, MailError};
use crate::shared::secret::Secret;

const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmtpTls {
    /// Começa sem criptografia e exige STARTTLS antes de enviar qualquer coisa (porta 587).
    StartTls,
    /// TLS desde o início (porta 465).
    Implicit,
    /// Sem criptografia: só para um servidor de testes local.
    None,
}

#[derive(Clone, Debug)]
pub struct SmtpSettings {
    pub host: String,
    pub port: u16,
    pub tls: SmtpTls,
    pub credentials: Option<(String, Secret)>,
    /// Remetente, no formato `Nome <endereco@dominio>`.
    pub from: String,
}

pub struct Smtp {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl Smtp {
    pub fn new(settings: &SmtpSettings) -> Result<Self, MailError> {
        let parameters =
            || TlsParameters::new(settings.host.clone()).map_err(|_| MailError::Configuration);
        let tls = match settings.tls {
            SmtpTls::StartTls => Tls::Required(parameters()?),
            SmtpTls::Implicit => Tls::Wrapper(parameters()?),
            SmtpTls::None => Tls::None,
        };
        let mut builder =
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(settings.host.as_str())
                .port(settings.port)
                .tls(tls)
                .timeout(Some(TIMEOUT));
        if let Some((user, password)) = &settings.credentials {
            builder =
                builder.credentials(Credentials::new(user.clone(), password.expose().to_owned()));
        }
        Ok(Self {
            transport: builder.build(),
            from: settings
                .from
                .parse()
                .map_err(|_| MailError::Configuration)?,
        })
    }

    pub async fn send(&self, mail: &Mail) -> Result<(), MailError> {
        let message = Message::builder()
            .from(self.from.clone())
            .to(mail.to.parse().map_err(|_| MailError::Invalid)?)
            .subject(mail.subject.as_str())
            .multipart(MultiPart::alternative_plain_html(
                mail.text.clone(),
                mail.html.clone(),
            ))
            .map_err(|_| MailError::Invalid)?;
        // A resposta do servidor costuma repetir o destinatário: só o código segue adiante.
        self.transport
            .send(message)
            .await
            .map(drop)
            .map_err(|error| match error.status() {
                Some(code) => MailError::Rejected(code.to_string()),
                None => MailError::Connection,
            })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use tokio::{
        io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
        net::{TcpListener, TcpStream},
    };

    use super::{SmtpSettings, SmtpTls};
    use crate::shared::mail::{Mail, MailError, Mailer};

    /// Atende uma conexão SMTP, recusa destinatários com "recusado" e devolve tudo o que recebeu.
    async fn serve_one(stream: TcpStream) -> String {
        let mut stream = BufReader::new(stream);
        let mut received = String::new();
        let mut in_data = false;
        stream.write_all(b"220 teste\r\n").await.unwrap();
        loop {
            let mut line = String::new();
            if stream.read_line(&mut line).await.unwrap() == 0 {
                return received;
            }
            received.push_str(&line);
            let reply: &[u8] = match line.trim_end() {
                "." if in_data => {
                    in_data = false;
                    b"250 aceito\r\n"
                }
                _ if in_data => continue,
                "DATA" => {
                    in_data = true;
                    b"354 pode enviar\r\n"
                }
                "QUIT" => return received,
                command if command.starts_with("RCPT") && command.contains("recusado") => {
                    b"550 <recusado@x.com> desconhecido\r\n"
                }
                _ => b"250 ok\r\n",
            };
            stream.write_all(reply).await.unwrap();
        }
    }

    async fn send_to(address: &str) -> (Result<(), MailError>, String) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mailer = Mailer::smtp(&SmtpSettings {
            host: "127.0.0.1".to_owned(),
            port: listener.local_addr().unwrap().port(),
            tls: SmtpTls::None,
            credentials: None,
            from: "Moxeva <nao-responda@localhost>".to_owned(),
        })
        .unwrap();
        let server =
            tokio::spawn(async move { serve_one(listener.accept().await.unwrap().0).await });
        let result = mailer
            .send(&Mail {
                kind: "signup",
                to: address.to_owned(),
                subject: "Sua senha foi alterada, João".to_owned(),
                html: "<p>corpo-html</p>".to_owned(),
                text: "corpo-texto".to_owned(),
            })
            .await;
        drop(mailer);
        (result, server.await.unwrap())
    }

    #[tokio::test]
    async fn smtp_entrega_a_mensagem() {
        let (result, received) = send_to("ana@x.com").await;
        result.unwrap();
        for expected in [
            "MAIL FROM:<nao-responda@localhost>",
            "RCPT TO:<ana@x.com>",
            "From: Moxeva <nao-responda@localhost>",
            // Acentos no assunto saem codificados (RFC 2047).
            "Subject: ",
            "=?utf-8?",
            "text/plain",
            "corpo-texto",
            "text/html",
            "<p>corpo-html</p>",
        ] {
            assert!(received.contains(expected), "{expected}\n{received}");
        }
    }

    #[tokio::test]
    async fn recusa_do_servidor_nao_revela_o_destinatario() {
        let (result, _) = send_to("recusado@x.com").await;
        let error = result.unwrap_err().to_string();
        assert!(error.contains("550"), "{error}");
        assert!(!error.contains("recusado@"), "{error}");
    }
}
