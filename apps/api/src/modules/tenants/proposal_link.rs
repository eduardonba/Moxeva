//! Contexto de quem tem o link de uma proposta (ADR-0018).
//!
//! É o único dos contextos de link que escreve, e só o que este tipo sabe fazer: marcar a própria
//! proposta como vista e responder. Não dá a conexão nem passa para dentro da empresa.

use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::context::{Scope, switch};
use crate::{
    app::Settings,
    modules::proposals::{Decision, ProposalState},
    shared::{audit, date, error::AppError, request::RequestContext, token::Token},
};

/// O que a API lê com o link.
#[derive(Debug)]
pub struct LinkedProposal {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub sent_by: Option<Uuid>,
    pub state: ProposalState,
    /// Nome da empresa no documento enviado.
    pub company: String,
    pub number: i32,
    pub valid_until: Date,
    /// Vazio se a proposta venceu: os valores nem saem do banco.
    pub document: Option<String>,
    pub closed_at: Option<OffsetDateTime>,
    /// Só se foi o cliente quem respondeu.
    pub decision_name: Option<String>,
    /// Se a empresa tem logo. Falso se a proposta venceu.
    pub has_logo: bool,
}

/// De onde veio um pedido, para o registro da proposta.
#[derive(Clone, Debug)]
pub struct Trace {
    /// Protegido como na auditoria.
    pub ip_hash: [u8; 32],
    pub user_agent: Option<String>,
}

impl Trace {
    pub fn of(settings: &Settings, request: &RequestContext) -> Result<Self, AppError> {
        Ok(Self {
            ip_hash: audit::hash_ip(&settings.audit_ip_key, request.ip)?,
            user_agent: request.user_agent.clone(),
        })
    }
}

/// Transação de quem tem o link de uma proposta: só alcança a própria.
pub struct ProposalLinkTx {
    tx: Transaction<'static, Postgres>,
    hash: [u8; 32],
    proposal: LinkedProposal,
}

impl ProposalLinkTx {
    /// Vazio se o link foi trocado, cancelado ou inventado, ou se a empresa está suspensa: não há
    /// como saber qual.
    pub async fn begin(db: &PgPool, token: &Token) -> Result<Option<Self>, AppError> {
        let hash = token.hash();
        let mut tx = db.begin().await?;
        switch(&mut tx, Scope::Link(hash)).await?;
        let found = sqlx::query!(
            r#"SELECT p.id, p.tenant_id, p.sent_by, s.state AS "state!",
                      p.document->'company'->>'name' AS "company!",
                      (p.document->>'number')::integer AS "number!",
                      p.valid_until AS "valid_until!",
                      CASE WHEN s.state <> 'expired' THEN p.document::text END AS document,
                      p.closed_at, p.decision_name,
                      EXISTS (SELECT 1 FROM tenant_logos l
                              WHERE l.tenant_id = p.tenant_id) AS "has_logo!"
               FROM proposals p,
                    LATERAL (SELECT proposal_state(p.status, p.valid_until, p.first_viewed_at)
                             AS state) s
               WHERE p.link_hash = $1
                 AND NOT EXISTS (SELECT 1 FROM tenant_blocks b
                                 WHERE b.tenant_id = p.tenant_id AND b.kind = 'suspended')"#,
            hash.as_slice(),
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = found else {
            return Ok(None);
        };
        Ok(Some(Self {
            tx,
            hash,
            proposal: LinkedProposal {
                id: row.id,
                tenant_id: row.tenant_id,
                sent_by: row.sent_by,
                state: ProposalState::from_stored(&row.state)?,
                company: row.company,
                number: row.number,
                valid_until: row.valid_until,
                document: row.document,
                closed_at: row.closed_at,
                decision_name: row.decision_name,
                has_logo: row.has_logo,
            },
        }))
    }

    pub fn proposal(&self) -> &LinkedProposal {
        &self.proposal
    }

    /// A logo de hoje. Vazio também se a proposta venceu: quem barra é o banco.
    pub async fn logo(&mut self) -> Result<Option<Vec<u8>>, AppError> {
        let image = sqlx::query_scalar!(
            "SELECT image FROM tenant_logos WHERE tenant_id = $1",
            self.proposal.tenant_id,
        )
        .fetch_optional(&mut *self.tx)
        .await?;
        Ok(image)
    }

    /// O dia em que a proposta foi respondida.
    pub async fn closed_on(&mut self) -> Result<Option<Date>, AppError> {
        match self.proposal.closed_at {
            Some(at) => date::local_day(&mut self.tx, at).await.map(Some),
            None => Ok(None),
        }
    }

    /// Só a primeira visita vira evento. Fora do prazo ou já respondida, nada muda.
    pub async fn mark_viewed(mut self, trace: &Trace) -> Result<(), AppError> {
        let first = sqlx::query!(
            "UPDATE proposals SET first_viewed_at = now(), last_viewed_at = now()
             WHERE link_hash = $1 AND first_viewed_at IS NULL
               AND status = 'sent' AND valid_until >= app_today()",
            self.hash.as_slice(),
        )
        .execute(&mut *self.tx)
        .await
        .map_err(gone)?;
        if first.rows_affected() == 1 {
            record(&mut self.tx, &self.proposal, "viewed", trace).await?;
        } else {
            // Uma visita que começou antes pode gravar depois: a data nunca volta.
            sqlx::query!(
                "UPDATE proposals SET last_viewed_at = greatest(last_viewed_at, now())
                 WHERE link_hash = $1 AND status = 'sent' AND valid_until >= app_today()",
                self.hash.as_slice(),
            )
            .execute(&mut *self.tx)
            .await
            .map_err(gone)?;
        }
        Ok(self.tx.commit().await?)
    }

    /// A proposta como ficou. Vazio se, na hora de gravar, ela já não aceitava resposta.
    pub async fn answer(
        mut self,
        decision: Decision,
        name: &str,
        note: Option<&str>,
        trace: &Trace,
    ) -> Result<Option<LinkedProposal>, AppError> {
        // Quem espera por outra resposta ou pela empresa confere tudo de novo depois da trava.
        let answered = sqlx::query_scalar!(
            "UPDATE proposals
             SET status = $2, closed_at = now(), decision_name = $3, decision_note = $4
             WHERE link_hash = $1 AND status = 'sent' AND valid_until >= app_today()
             RETURNING closed_at",
            self.hash.as_slice(),
            decision.key(),
            name,
            note,
        )
        .fetch_optional(&mut *self.tx)
        .await
        .map_err(gone)?;
        let Some(closed_at) = answered else {
            return Ok(None);
        };
        record(&mut self.tx, &self.proposal, decision.key(), trace).await?;
        self.tx.commit().await?;
        Ok(Some(LinkedProposal {
            state: decision.into(),
            closed_at,
            decision_name: Some(name.to_owned()),
            ..self.proposal
        }))
    }
}

/// A empresa foi suspensa depois de o link abrir: para o cliente, ele deixou de valer.
fn gone(error: sqlx::Error) -> AppError {
    match error.into() {
        AppError::TenantSuspended => AppError::InvalidLink,
        error => error,
    }
}

/// Sem `RETURNING` nem `ON CONFLICT`: os dois pedem uma leitura que este contexto não tem.
async fn record(
    conn: &mut PgConnection,
    proposal: &LinkedProposal,
    kind: &str,
    trace: &Trace,
) -> Result<(), AppError> {
    sqlx::query!(
        "INSERT INTO proposal_events (id, tenant_id, proposal_id, type, ip_hash, user_agent)
         VALUES ($1, $2, $3, $4, $5, $6)",
        Uuid::now_v7(),
        proposal.tenant_id,
        proposal.id,
        kind,
        trace.ip_hash.as_slice(),
        trace.user_agent.as_deref(),
    )
    .execute(conn)
    .await
    .map_err(gone)?;
    Ok(())
}
