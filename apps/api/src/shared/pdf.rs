//! Geração de PDF: poucos de cada vez, porque cada um ocupa um núcleo e não pode ser interrompido.

use std::{sync::Arc, time::Duration};

use axum::{
    http::header,
    response::{IntoResponse, Response},
};
use documents::Sheet;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use utoipa::ToSchema;

use super::error::AppError;

/// O arquivo, só para o contrato: sem isto ele viraria uma lista de números.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct PdfFile(pub Vec<u8>);

#[derive(Clone)]
pub struct PdfQueue {
    slots: Arc<Semaphore>,
    /// Quanto um pedido espera por uma vaga.
    wait: Duration,
}

impl PdfQueue {
    pub fn new(slots: usize, wait: Duration) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(slots)),
            wait,
        }
    }

    /// Não chame com uma transação aberta: a conexão ficaria presa durante a espera e a geração.
    pub async fn render(&self, sheet: Sheet) -> Result<Vec<u8>, AppError> {
        self.run(move || {
            documents::render(&sheet).map_err(|error| {
                tracing::error!(%error, "PDF não gerado");
                AppError::Internal("falha ao gerar o PDF")
            })
        })
        .await
    }

    async fn run(
        &self,
        work: impl FnOnce() -> Result<Vec<u8>, AppError> + Send + 'static,
    ) -> Result<Vec<u8>, AppError> {
        let slot = self.slot().await?;
        tokio::task::spawn_blocking(move || {
            // A vaga acompanha a geração: quem desiste não a devolve antes da hora.
            let _slot = slot;
            work()
        })
        .await
        .map_err(|_| AppError::Internal("a geração do PDF parou no meio"))?
    }

    async fn slot(&self) -> Result<OwnedSemaphorePermit, AppError> {
        let acquire = Arc::clone(&self.slots).acquire_owned();
        match tokio::time::timeout(self.wait, acquire).await {
            Ok(Ok(permit)) => Ok(permit),
            _ => Err(AppError::Busy),
        }
    }
}

/// O nome é sempre fixo, sem nada que alguém digitou.
pub fn response(name: &str, bytes: Vec<u8>) -> Response {
    let headers = [
        (header::CONTENT_TYPE, "application/pdf".to_owned()),
        (
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}\""),
        ),
    ];
    (headers, bytes).into_response()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::mpsc;

    use tokio::{sync::mpsc::unbounded_channel, time::timeout};

    use super::*;

    const SHORT: Duration = Duration::from_millis(100);
    const LONG: Duration = Duration::from_secs(60);

    #[tokio::test]
    async fn tres_ao_mesmo_tempo() {
        let queue = PdfQueue::new(2, SHORT);
        let patient = PdfQueue {
            wait: LONG,
            ..queue.clone()
        };
        let (started, mut running) = unbounded_channel();
        // Uma geração que só acaba quando mandarem.
        let hold = || {
            let (finish, wait) = mpsc::channel::<()>();
            let (queue, started) = (patient.clone(), started.clone());
            let request = tokio::spawn(async move {
                let work = move || {
                    started.send(()).unwrap();
                    wait.recv().unwrap();
                    Ok(Vec::new())
                };
                queue.run(work).await
            });
            (request, finish)
        };
        let (first, finish_first) = hold();
        let (second, finish_second) = hold();
        for _ in 0..2 {
            timeout(LONG, running.recv()).await.unwrap().unwrap();
        }
        let render = |queue: &PdfQueue| {
            let queue = queue.clone();
            async move { queue.run(|| Ok(b"terceiro".to_vec())).await }
        };
        assert!(matches!(render(&queue).await, Err(AppError::Busy)));

        // Quem pediu a primeira desistiu, mas ela ainda está rodando.
        first.abort();
        assert!(first.await.unwrap_err().is_cancelled());
        assert!(matches!(render(&queue).await, Err(AppError::Busy)));

        let mut waiting = Box::pin(render(&patient));
        assert!(timeout(SHORT, &mut waiting).await.is_err(), "ainda espera");
        finish_first.send(()).unwrap();
        assert_eq!(waiting.await.unwrap(), b"terceiro");
        finish_second.send(()).unwrap();
        second.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn geracao_que_quebra_devolve_a_vaga() {
        let queue = PdfQueue::new(1, LONG);
        let broken = queue.run(|| panic!("de propósito")).await;
        assert!(matches!(broken, Err(AppError::Internal(_))), "{broken:?}");
        let sheet = Sheet {
            title: "Reforma".to_owned(),
            ..Sheet::default()
        };
        assert!(queue.render(sheet).await.unwrap().starts_with(b"%PDF"));
    }
}
