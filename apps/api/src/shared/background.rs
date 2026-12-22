//! Tarefas que continuam depois da resposta, como o envio de e-mails.

use std::{future::Future, sync::Arc, time::Duration};

use tokio::sync::Semaphore;
use tokio_util::task::TaskTracker;

use super::mail::{Mail, Mailer};

/// Espera antes da 2ª e da 3ª tentativa de envio.
const MAIL_RETRY_DELAYS: [Duration; 2] = [Duration::from_secs(2), Duration::from_secs(10)];

#[derive(Clone)]
pub struct Background {
    tasks: TaskTracker,
    slots: Arc<Semaphore>,
}

impl Background {
    pub fn new(max: usize) -> Self {
        Self {
            tasks: TaskTracker::new(),
            slots: Arc::new(Semaphore::new(max)),
        }
    }

    /// Executa sem segurar a resposta. Com `max` tarefas em curso, descarta a nova: uma fila
    /// sem fim consumiria toda a memória.
    pub fn spawn(&self, task: impl Future<Output = ()> + Send + 'static) {
        let Ok(slot) = Arc::clone(&self.slots).try_acquire_owned() else {
            tracing::warn!("tarefa de fundo descartada: limite atingido");
            return;
        };
        self.tasks.spawn(async move {
            let _slot = slot;
            task.await;
        });
    }

    /// Espera as tarefas em curso terminarem.
    pub async fn idle(&self) {
        self.tasks.close();
        self.tasks.wait().await;
        self.tasks.reopen();
    }
}

/// Envia com até 3 tentativas. A falha final registra o tipo da mensagem, nunca o destinatário
/// nem o link.
pub async fn deliver(mailer: &Mailer, mail: &Mail) {
    let mut delays = MAIL_RETRY_DELAYS.into_iter();
    loop {
        let Err(error) = mailer.send(mail).await else {
            tracing::info!(kind = mail.kind, "e-mail enviado");
            return;
        };
        let Some(delay) = delays.next() else {
            tracing::error!(kind = mail.kind, %error, "e-mail não enviado");
            return;
        };
        tracing::warn!(kind = mail.kind, %error, "falha ao enviar e-mail; nova tentativa em breve");
        tokio::time::sleep(delay).await;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Background, deliver};
    use crate::shared::mail::{Mail, Mailer};

    fn mail() -> Mail {
        Mail {
            kind: "signup",
            to: "ana@x.com".to_owned(),
            subject: "Assunto".to_owned(),
            html: "<p>segredo</p>".to_owned(),
            text: "segredo".to_owned(),
        }
    }

    #[tokio::test(start_paused = true)]
    async fn falha_e_repetida_ate_3_vezes() {
        let recovers = Mailer::failing(2);
        deliver(&recovers, &mail()).await;
        assert_eq!(recovers.sent().len(), 1);

        let gives_up = Mailer::failing(3);
        deliver(&gives_up, &mail()).await;
        assert_eq!(gives_up.sent().len(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn encerramento_espera_os_envios() {
        let background = Background::new(4);
        let mailer = Mailer::failing(1);
        let task_mailer = mailer.clone();
        background.spawn(async move { deliver(&task_mailer, &mail()).await });
        background.idle().await;
        assert_eq!(mailer.sent().len(), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn acima_do_limite_a_tarefa_e_descartada() {
        let background = Background::new(1);
        let mailer = Mailer::memory();
        for _ in 0..2 {
            let mailer = mailer.clone();
            background.spawn(async move {
                tokio::time::sleep(Duration::from_secs(1)).await;
                deliver(&mailer, &mail()).await;
            });
        }
        background.idle().await;
        assert_eq!(mailer.sent().len(), 1);
    }
}
