//! Consultas do painel. Filtram pela empresa além do RLS: são duas barreiras (ADR-0008).

use rust_decimal::Decimal;
use time::{Date, OffsetDateTime};

use super::dto::{Activity, ActivityKind, Amount, Period};
use crate::{
    modules::tenants::TenantTx,
    shared::{error::AppError, money::Money},
};

const MAX_ACTIVITIES: i64 = 10;

/// Quando o período começa. Calculado antes das outras consultas: refazer a conta de datas em
/// cada linha era o que mais pesava nelas.
pub struct Start {
    pub day: Date,
    /// A meia-noite dele em São Paulo.
    pub at: OffsetDateTime,
}

pub async fn start(tx: &mut TenantTx, period: Period) -> Result<Start, AppError> {
    let start = sqlx::query!(
        r#"SELECT day AS "day!", day::timestamp AT TIME ZONE 'America/Sao_Paulo' AS "at!"
           FROM (SELECT CASE $1::text
                   WHEN 'day' THEN app_today() - 29
                   WHEN 'week' THEN app_today() - 89
                   ELSE (date_trunc('month', app_today()::timestamp) - interval '11 months')::date
                 END AS day) d"#,
        period.step(),
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(Start {
        day: start.day,
        at: start.at,
    })
}

pub struct Counts {
    pub started: bool,
    pub customers: i64,
    pub budgets: Amount,
    pub open: Amount,
}

/// O contador de números não volta atrás quando um orçamento é excluído: por isso é ele quem diz
/// se a empresa já começou.
pub async fn counts(tx: &mut TenantTx, start: &Start) -> Result<Counts, AppError> {
    let tenant_id = tx.tenant_id();
    let row = sqlx::query!(
        r#"SELECT EXISTS (SELECT 1 FROM budget_counters WHERE tenant_id = $1) AS "started!",
                  (SELECT count(*) FROM customers
                   WHERE tenant_id = $1 AND archived_at IS NULL) AS "customers!",
                  created.count AS "created!", created.total AS "created_total!",
                  waiting.count AS "waiting!", waiting.total AS "waiting_total!"
           FROM (SELECT count(*) AS count, coalesce(sum(coalesce(p.total, b.total)), 0) AS total
                 FROM budgets b
                 LEFT JOIN proposals p ON p.tenant_id = b.tenant_id AND p.budget_id = b.id
                                          AND p.status = 'approved'
                 WHERE b.tenant_id = $1 AND b.created_at >= $2) created,
                (SELECT count(*) AS count, coalesce(sum(total), 0) AS total
                 FROM proposals
                 WHERE tenant_id = $1 AND status = 'sent'
                   AND valid_until >= (SELECT app_today())) waiting"#,
        tenant_id,
        start.at,
    )
    .fetch_one(tx.conn())
    .await?;
    let amount = |count, total| Amount {
        count,
        total: Money::from_stored(total),
    };
    Ok(Counts {
        started: row.started,
        customers: row.customers,
        budgets: amount(row.created, row.created_total),
        open: amount(row.waiting, row.waiting_total),
    })
}

/// Um ponto do gráfico, com o que os cartões somam.
pub struct Step {
    pub day: Date,
    pub sent: Decimal,
    pub approved: Decimal,
    pub approvals: i64,
    pub closings: i64,
}

pub async fn steps(
    tx: &mut TenantTx,
    period: Period,
    start: &Start,
) -> Result<Vec<Step>, AppError> {
    let tenant_id = tx.tenant_id();
    let steps = sqlx::query_as!(
        Step,
        r#"WITH last AS (
             -- A última versão enviada de cada orçamento, e só ela.
             SELECT DISTINCT ON (budget_id) status, total, sent_at, closed_at, valid_until
             FROM proposals WHERE tenant_id = $1 AND status <> 'draft'
             ORDER BY budget_id, version DESC
           ), days AS (
             SELECT total, status = 'approved' AS approved,
               CASE WHEN sent_at >= $3
                    THEN (sent_at AT TIME ZONE 'America/Sao_Paulo')::date END AS sent_on,
               -- Uma vencida conta no dia em que venceu, mesmo que ninguém a tenha aberto depois.
               CASE WHEN status = 'expired'
                         OR (status = 'sent' AND valid_until < (SELECT app_today()))
                    THEN valid_until
                    WHEN status IN ('approved', 'rejected') AND closed_at >= $3
                    THEN (closed_at AT TIME ZONE 'America/Sao_Paulo')::date END AS closed_on
             FROM last
           ), facts AS (
             SELECT sent_on AS day, sum(total) AS sent, 0::numeric AS approved,
                    0::bigint AS approvals, 0::bigint AS closings
             FROM days WHERE sent_on >= $2 GROUP BY 1
             UNION ALL
             SELECT closed_on, 0, coalesce(sum(total) FILTER (WHERE approved), 0),
                    count(*) FILTER (WHERE approved), count(*)
             FROM days WHERE closed_on >= $2 GROUP BY 1
           ), sums AS (
             SELECT date_trunc($4::text, day::timestamp)::date AS step, sum(sent) AS sent,
                    sum(approved) AS approved, sum(approvals) AS approvals,
                    sum(closings) AS closings
             FROM facts GROUP BY 1
           )
           SELECT greatest(p::date, $2) AS "day!", coalesce(sent, 0) AS "sent!",
                  coalesce(approved, 0) AS "approved!",
                  coalesce(approvals, 0)::bigint AS "approvals!",
                  coalesce(closings, 0)::bigint AS "closings!"
           FROM generate_series(date_trunc($4::text, $2::date::timestamp), app_today()::timestamp,
                                ('1 ' || $4::text)::interval) p
           LEFT JOIN sums ON sums.step = p::date
           ORDER BY 1"#,
        tenant_id,
        start.day,
        start.at,
        period.step(),
    )
    .fetch_all(tx.conn())
    .await?;
    Ok(steps)
}

/// As mais novas de cada lado bastam: as outras não caberiam na lista.
pub async fn activities(tx: &mut TenantTx) -> Result<Vec<Activity>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"SELECT a.kind AS "kind!", a.budget_id AS "budget_id!", a.proposal_id,
                  b.number AS "number!", c.name AS "customer!", a.by_company AS "by_company!",
                  a.at AS "at!"
           FROM (
             (SELECT 'created' AS kind, id, id AS budget_id, NULL::uuid AS proposal_id,
                     false AS by_company, created_at AS at
              FROM budgets WHERE tenant_id = $1
              ORDER BY created_at DESC, id DESC LIMIT $2)
             UNION ALL
             (SELECT e.type, e.id, p.budget_id, p.id,
                     e.type IN ('approved', 'rejected') AND e.actor_user_id IS NOT NULL,
                     e.created_at
              FROM proposal_events e
              JOIN proposals p ON p.tenant_id = e.tenant_id AND p.id = e.proposal_id
              WHERE e.tenant_id = $1 AND e.type IN ('sent', 'viewed', 'approved', 'rejected')
              ORDER BY e.created_at DESC, e.id DESC LIMIT $2)
             ORDER BY at DESC, id DESC LIMIT $2
           ) a
           JOIN budgets b ON b.tenant_id = $1 AND b.id = a.budget_id
           JOIN customers c ON c.tenant_id = $1 AND c.id = b.customer_id
           ORDER BY a.at DESC, a.id DESC"#,
        tenant_id,
        MAX_ACTIVITIES,
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(Activity {
                kind: ActivityKind::from_stored(&row.kind)?,
                budget_id: row.budget_id,
                proposal_id: row.proposal_id,
                number: row.number,
                customer: row.customer,
                by_company: row.by_company,
                at: row.at,
            })
        })
        .collect()
}
