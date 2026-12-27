//! Consultas de propostas. Filtram pela empresa além do RLS: são duas barreiras (ADR-0008).

use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::{
    document::StoredDocument,
    dto::{
        BudgetProposal, LiveProposal, ProposalAnswer, ProposalData, ProposalEvent,
        ProposalEventKind, ProposalQuery, ProposalSummary,
    },
    state::{Decision, ProposalState},
};
use crate::{
    modules::{
        customers::CustomerRef,
        tenants::{TenantTx, Trace},
    },
    shared::{
        error::AppError,
        money::Money,
        pagination::{PAGE_SIZE, offset},
    },
};

/// Tipo dos eventos de proposta na auditoria.
pub const ENTITY: &str = "proposal";

/// Quantos eventos a página mostra. Só trocar o link muitas vezes passa disto.
const MAX_EVENTS: i64 = 100;

/// Uma proposta como está gravada.
#[derive(Debug)]
pub struct ProposalRow {
    pub budget_id: Uuid,
    /// Número do orçamento.
    pub number: i32,
    pub version: i16,
    pub state: ProposalState,
    pub data: ProposalData,
    /// Vazio num rascunho.
    pub document: Option<StoredDocument>,
    pub revision: i32,
    pub sent_at: Option<OffsetDateTime>,
    pub first_viewed_at: Option<OffsetDateTime>,
    pub last_viewed_at: Option<OffsetDateTime>,
    pub closed_at: Option<OffsetDateTime>,
    pub answer: Option<ProposalAnswer>,
    pub created_at: OffsetDateTime,
}

/// O que as regras precisam saber das versões de um orçamento.
#[derive(Debug)]
pub struct Version {
    pub id: Uuid,
    pub version: i16,
    pub state: ProposalState,
    pub title: String,
    pub intro: Option<String>,
    pub terms: Option<String>,
}

/// Quantas passam pela busca e pelo filtro.
pub async fn count(tx: &mut TenantTx, query: &ProposalQuery) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let states = query.state.map(|state| state.states());
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!"
           FROM proposals p
           JOIN budgets b ON b.tenant_id = p.tenant_id AND b.id = p.budget_id
           JOIN customers c ON c.tenant_id = b.tenant_id AND c.id = b.customer_id
           WHERE p.tenant_id = $1
             AND ($2::text[] IS NULL
                  OR proposal_state(p.status, p.valid_until, p.first_viewed_at) = ANY ($2))
             AND ($3::text IS NULL OR b.number = $5::integer
                  OR strpos(b.search_text, $3) > 0 OR strpos(c.search_text, $3) > 0
                  OR strpos(c.search_text, $4::text) > 0)"#,
        tenant_id,
        states.as_deref(),
        query.list.text(),
        query.list.compact(),
        query.list.number(),
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(count)
}

/// Da mais nova para a mais antiga. Quem busca `12` vê primeiro as do orçamento 12.
pub async fn list(
    tx: &mut TenantTx,
    query: &ProposalQuery,
    page: i64,
) -> Result<Vec<ProposalSummary>, AppError> {
    let tenant_id = tx.tenant_id();
    let states = query.state.map(|state| state.states());
    let rows = sqlx::query!(
        r#"SELECT p.id, p.budget_id, b.number, p.version, p.title,
                  proposal_state(p.status, p.valid_until, p.first_viewed_at) AS "state!",
                  CASE WHEN p.status = 'draft' AND (
                         SELECT a.id FROM proposals a
                         WHERE a.tenant_id = p.tenant_id AND a.budget_id = p.budget_id
                           AND a.status = 'approved') IS NOT NULL
                       THEN NULL ELSE coalesce(p.total, b.total) END AS total,
                  p.valid_until, p.sent_at, p.created_at,
                  b.archived_at IS NOT NULL AS "budget_archived!",
                  c.id AS customer_id, c.name AS customer_name,
                  c.archived_at IS NOT NULL AS "customer_archived!"
           FROM proposals p
           JOIN budgets b ON b.tenant_id = p.tenant_id AND b.id = p.budget_id
           JOIN customers c ON c.tenant_id = b.tenant_id AND c.id = b.customer_id
           WHERE p.tenant_id = $1
             AND ($2::text[] IS NULL
                  OR proposal_state(p.status, p.valid_until, p.first_viewed_at) = ANY ($2))
             AND ($3::text IS NULL OR b.number = $5::integer
                  OR strpos(b.search_text, $3) > 0 OR strpos(c.search_text, $3) > 0
                  OR strpos(c.search_text, $4::text) > 0)
           ORDER BY (b.number = $5::integer) DESC NULLS LAST, p.id DESC
           LIMIT $6 OFFSET $7"#,
        tenant_id,
        states.as_deref(),
        query.list.text(),
        query.list.compact(),
        query.list.number(),
        PAGE_SIZE,
        offset(page),
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(ProposalSummary {
                id: row.id,
                budget_id: row.budget_id,
                number: row.number,
                version: row.version,
                title: row.title,
                customer: CustomerRef {
                    id: row.customer_id,
                    name: row.customer_name,
                    archived: row.customer_archived,
                },
                state: ProposalState::from_stored(&row.state)?,
                total: row.total.map(Money::from_stored),
                valid_until: row.valid_until,
                sent_at: row.sent_at,
                created_at: row.created_at,
                budget_archived: row.budget_archived,
            })
        })
        .collect()
}

pub async fn find(tx: &mut TenantTx, id: Uuid) -> Result<Option<ProposalRow>, AppError> {
    let tenant_id = tx.tenant_id();
    // Uma vencida que ninguém encerrou ainda diz quando venceu.
    let found = sqlx::query!(
        r#"SELECT p.budget_id, b.number, p.version, s.state AS "state!", p.title, p.intro, p.terms,
                  p.valid_until, p.document::text AS document, p.revision, p.sent_at,
                  p.first_viewed_at, p.last_viewed_at,
                  CASE WHEN p.status = 'sent' AND s.state = 'expired'
                       THEN app_day_end(p.valid_until) ELSE p.closed_at END AS closed_at,
                  p.decision_name, p.decision_note, p.created_at, u.name AS "registered_by?"
           FROM proposals p
           JOIN budgets b ON b.tenant_id = p.tenant_id AND b.id = p.budget_id
           CROSS JOIN LATERAL
             (SELECT proposal_state(p.status, p.valid_until, p.first_viewed_at) AS state) s
           LEFT JOIN proposal_events e
             ON e.tenant_id = p.tenant_id AND e.proposal_id = p.id AND e.type = p.status
                AND p.status IN ('approved', 'rejected')
           LEFT JOIN users u ON u.id = e.actor_user_id
           WHERE p.tenant_id = $1 AND p.id = $2"#,
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    let Some(row) = found else {
        return Ok(None);
    };
    let state = ProposalState::from_stored(&row.state)?;
    let decision = match state {
        ProposalState::Approved => Some(Decision::Approved),
        ProposalState::Rejected => Some(Decision::Rejected),
        _ => None,
    };
    let answer = decision
        .zip(row.closed_at)
        .map(|(decision, at)| ProposalAnswer {
            decision,
            by_client: row.decision_name.is_some(),
            name: row.decision_name.or(row.registered_by),
            note: row.decision_note,
            at,
        });
    Ok(Some(ProposalRow {
        budget_id: row.budget_id,
        number: row.number,
        version: row.version,
        state,
        data: ProposalData {
            title: row.title,
            intro: row.intro,
            terms: row.terms,
            valid_until: row.valid_until,
        },
        document: row
            .document
            .as_deref()
            .map(StoredDocument::parse)
            .transpose()?,
        revision: row.revision,
        sent_at: row.sent_at,
        first_viewed_at: row.first_viewed_at,
        last_viewed_at: row.last_viewed_at,
        closed_at: row.closed_at,
        answer,
        created_at: row.created_at,
    }))
}

/// Prende a proposta até o fim da transação e a lê já com o que outra pessoa, ou o cliente, acabou
/// de gravar.
pub async fn lock(tx: &mut TenantTx, id: Uuid) -> Result<Option<ProposalRow>, AppError> {
    let tenant_id = tx.tenant_id();
    let locked = sqlx::query_scalar!(
        "SELECT id FROM proposals WHERE tenant_id = $1 AND id = $2 FOR NO KEY UPDATE",
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    match locked {
        Some(id) => find(tx, id).await,
        None => Ok(None),
    }
}

/// Prende todas as versões de um orçamento, da menor para a maior. O orçamento já está preso.
pub async fn lock_versions(tx: &mut TenantTx, budget_id: Uuid) -> Result<Vec<Version>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"SELECT id, version, title, intro, terms,
                  proposal_state(status, valid_until, first_viewed_at) AS "state!"
           FROM proposals WHERE tenant_id = $1 AND budget_id = $2
           ORDER BY version
           FOR NO KEY UPDATE"#,
        tenant_id,
        budget_id,
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(Version {
                id: row.id,
                version: row.version,
                state: ProposalState::from_stored(&row.state)?,
                title: row.title,
                intro: row.intro,
                terms: row.terms,
            })
        })
        .collect()
}

/// A outra versão do mesmo orçamento que está valendo. O banco garante que só há uma.
pub async fn live(
    tx: &mut TenantTx,
    budget_id: Uuid,
    except: Uuid,
) -> Result<Option<LiveProposal>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query!(
        r#"SELECT version, proposal_state(status, valid_until, first_viewed_at) AS "state!"
           FROM proposals
           WHERE tenant_id = $1 AND budget_id = $2 AND id <> $3
             AND (status = 'approved' OR (status = 'sent' AND valid_until >= app_today()))"#,
        tenant_id,
        budget_id,
        except,
    )
    .fetch_optional(tx.conn())
    .await?;
    found
        .map(|row| {
            Ok(LiveProposal {
                version: row.version,
                state: ProposalState::from_stored(&row.state)?,
            })
        })
        .transpose()
}

/// Todas as versões de um orçamento, da mais nova para a mais antiga. Não prende nada: quem
/// decide algo com isto já prendeu o orçamento.
pub async fn of_budget(
    tx: &mut TenantTx,
    budget_id: Uuid,
) -> Result<Vec<BudgetProposal>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"SELECT p.id, p.version, s.state AS "state!",
                  CASE WHEN p.status = 'draft' AND (
                         SELECT a.id FROM proposals a
                         WHERE a.tenant_id = p.tenant_id AND a.budget_id = p.budget_id
                           AND a.status = 'approved') IS NOT NULL
                       THEN NULL ELSE coalesce(p.total, b.total) END AS total,
                  p.sent_at,
                  CASE WHEN p.status = 'sent' AND s.state = 'expired'
                       THEN app_day_end(p.valid_until) ELSE p.closed_at END AS closed_at
           FROM proposals p
           JOIN budgets b ON b.tenant_id = p.tenant_id AND b.id = p.budget_id
           CROSS JOIN LATERAL
             (SELECT proposal_state(p.status, p.valid_until, p.first_viewed_at) AS state) s
           WHERE p.tenant_id = $1 AND p.budget_id = $2
           ORDER BY p.version DESC"#,
        tenant_id,
        budget_id,
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(BudgetProposal {
                id: row.id,
                version: row.version,
                state: ProposalState::from_stored(&row.state)?,
                total: row.total.map(Money::from_stored),
                sent_at: row.sent_at,
                closed_at: row.closed_at,
            })
        })
        .collect()
}

/// O que o cliente recebeu. Só para o que já foi enviado.
pub async fn document(tx: &mut TenantTx, id: Uuid) -> Result<StoredDocument, AppError> {
    let tenant_id = tx.tenant_id();
    let json = sqlx::query_scalar!(
        "SELECT document::text FROM proposals WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .fetch_one(tx.conn())
    .await?
    .ok_or(AppError::Internal("rascunho não tem documento"))?;
    StoredDocument::parse(&json)
}

/// Rascunho novo. A validade do orçamento só vem se ainda não passou.
pub async fn insert(
    tx: &mut TenantTx,
    budget_id: Uuid,
    version: i16,
    title: &str,
    intro: Option<&str>,
    terms: Option<&str>,
    valid_until: Option<Date>,
) -> Result<Uuid, AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO proposals
           (id, tenant_id, budget_id, version, title, intro, terms, valid_until, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7,
                 CASE WHEN $8::date >= app_today() THEN $8::date END, $9)",
        id,
        tenant_id,
        budget_id,
        version,
        title,
        intro,
        terms,
        valid_until,
        user_id,
    )
    .execute(tx.conn())
    .await?;
    Ok(id)
}

pub async fn update(tx: &mut TenantTx, id: Uuid, data: &ProposalData) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE proposals
         SET title = $3, intro = $4, terms = $5, valid_until = $6, revision = revision + 1
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        data.title,
        data.intro.as_deref(),
        data.terms.as_deref(),
        data.valid_until,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn delete(tx: &mut TenantTx, id: Uuid) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "DELETE FROM proposals WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// O orçamento de uma proposta, sem prender nada. Ele não muda.
pub async fn budget_of(tx: &mut TenantTx, id: Uuid) -> Result<Option<Uuid>, AppError> {
    let tenant_id = tx.tenant_id();
    let budget_id = sqlx::query_scalar!(
        "SELECT budget_id FROM proposals WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(budget_id)
}

/// Hoje em São Paulo e o último dia que uma validade pode ter.
pub async fn sending_days(tx: &mut TenantTx) -> Result<(Date, Date), AppError> {
    let days = sqlx::query!(
        r#"SELECT app_today() AS "today!",
                  (app_today() + interval '1 year')::date AS "latest!""#
    )
    .fetch_one(tx.conn())
    .await?;
    Ok((days.today, days.latest))
}

/// Abre o lugar para uma versão nova. A enviada que já venceu fica como vencida, com o link; a que
/// ainda valia é cancelada, perde o link e volta daqui, com a versão.
pub async fn retire(tx: &mut TenantTx, budget_id: Uuid) -> Result<Option<(Uuid, i16)>, AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE proposals SET status = 'expired', closed_at = app_day_end(valid_until)
         WHERE tenant_id = $1 AND budget_id = $2 AND status = 'sent'
           AND valid_until < app_today()",
        tenant_id,
        budget_id,
    )
    .execute(tx.conn())
    .await?;
    let replaced = sqlx::query!(
        "UPDATE proposals
         SET status = 'canceled', closed_at = now(), link_id = NULL, link_hash = NULL
         WHERE tenant_id = $1 AND budget_id = $2 AND status = 'sent'
         RETURNING id, version",
        tenant_id,
        budget_id,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(replaced.map(|row| (row.id, row.version)))
}

/// Congela o rascunho com a folha pronta e o link novo.
pub async fn send(
    tx: &mut TenantTx,
    id: Uuid,
    document: &StoredDocument,
    link_id: Uuid,
    link_hash: [u8; 32],
) -> Result<(), AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    sqlx::query!(
        "UPDATE proposals
         SET status = 'sent', document = $3::text::jsonb, total = $4, link_id = $5,
             link_hash = $6, sent_by = $7, sent_at = now(), revision = revision + 1
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        document.to_json()?,
        document.shown.total.amount(),
        link_id,
        link_hash.as_slice(),
        user_id,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// De que o link é feito, e o hash do que foi entregue. Sem `Debug`: não é para log.
pub struct StoredLink {
    pub id: Uuid,
    pub hash: Vec<u8>,
}

/// Vazio se a proposta não tem link: rascunho ou cancelada.
pub async fn link(tx: &mut TenantTx, id: Uuid) -> Result<Option<StoredLink>, AppError> {
    let tenant_id = tx.tenant_id();
    let row = sqlx::query!(
        "SELECT link_id, link_hash FROM proposals WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(row
        .link_id
        .zip(row.link_hash)
        .map(|(id, hash)| StoredLink { id, hash }))
}

pub async fn replace_link(
    tx: &mut TenantTx,
    id: Uuid,
    link_id: Uuid,
    link_hash: [u8; 32],
) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE proposals SET link_id = $3, link_hash = $4 WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        link_id,
        link_hash.as_slice(),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn cancel(tx: &mut TenantTx, id: Uuid) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE proposals
         SET status = 'canceled', closed_at = now(), link_id = NULL, link_hash = NULL
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Resposta registrada pela empresa. Sem nome: só o cliente assina, pelo link.
pub async fn answer(
    tx: &mut TenantTx,
    id: Uuid,
    decision: Decision,
    note: Option<&str>,
) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE proposals SET status = $3, closed_at = now(), decision_note = $4
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        decision.key(),
        note,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Na história da proposta, em nome de quem está na empresa.
pub async fn add_event(
    tx: &mut TenantTx,
    id: Uuid,
    kind: ProposalEventKind,
    trace: &Trace,
) -> Result<(), AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    sqlx::query!(
        "INSERT INTO proposal_events
           (id, tenant_id, proposal_id, type, actor_user_id, ip_hash, user_agent)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        Uuid::now_v7(),
        tenant_id,
        id,
        kind.key(),
        user_id,
        trace.ip_hash.as_slice(),
        trace.user_agent.as_deref(),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Do mais novo para o mais antigo. Sem IP nem navegador, que ficam só no banco.
pub async fn events(tx: &mut TenantTx, id: Uuid) -> Result<Vec<ProposalEvent>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"SELECT e.type AS kind, e.created_at, u.name AS "by?"
           FROM proposal_events e LEFT JOIN users u ON u.id = e.actor_user_id
           WHERE e.tenant_id = $1 AND e.proposal_id = $2
           ORDER BY e.created_at DESC, e.id DESC
           LIMIT $3"#,
        tenant_id,
        id,
        MAX_EVENTS,
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(ProposalEvent {
                kind: ProposalEventKind::from_stored(&row.kind)?,
                by: row.by,
                at: row.created_at,
            })
        })
        .collect()
}
