//! IP, navegador e identificador do pedido não são lidos aqui, nem para descartar depois.

use serde_json::Value;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::dto::{AuditDetails, AuditEntry, AuditPerson, AuditTarget, NameChange, TargetKind};
use crate::{
    modules::tenants::TenantTx,
    shared::{audit::TenantAction, error::AppError, pagination::PAGE_SIZE},
};

/// Lugar na lista: a hora e, no mesmo instante, o identificador.
pub type Point = (OffsetDateTime, Uuid);

// As consultas leem 26: uma a mais do que a página, para saber se há outra. O número vai escrito
// nelas porque, num parâmetro, o banco não o leva em conta ao escolher como procurar.
const _: () = assert!(PAGE_SIZE == 25);

/// O primeiro instante que entra e o primeiro que já não entra. Nunca antes de 1 ano.
pub async fn limits(
    tx: &mut TenantTx,
    from: Option<Date>,
    to: Option<Date>,
) -> Result<(OffsetDateTime, OffsetDateTime), AppError> {
    let row = sqlx::query!(
        r#"SELECT greatest(now() - interval '1 year',
                           $1::date::timestamp AT TIME ZONE 'America/Sao_Paulo') AS "since!",
                  coalesce(($2::date + 1)::timestamp AT TIME ZONE 'America/Sao_Paulo',
                           now() + interval '1 day') AS "until!""#,
        from,
        to,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok((row.since, row.until))
}

/// Onde o registro está na lista e quem o fez.
pub async fn find(tx: &mut TenantTx, id: Uuid) -> Result<Option<(Point, Option<Uuid>)>, AppError> {
    let tenant_id = tx.tenant_id();
    let row = sqlx::query!(
        "SELECT created_at, actor_user_id FROM audit_logs WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(row.map(|row| ((row.created_at, id), row.actor_user_id)))
}

// Três consultas de propósito. Numa só, com "se houver filtro", o banco escolheria uma estratégia
// ruim para todos os casos.

pub async fn recent(
    tx: &mut TenantTx,
    since: OffsetDateTime,
    start: Point,
) -> Result<Vec<Uuid>, AppError> {
    let tenant_id = tx.tenant_id();
    let ids = sqlx::query_scalar!(
        "SELECT id FROM audit_logs
         WHERE tenant_id = $1 AND created_at >= $2 AND (created_at, id) < ($3, $4)
         ORDER BY created_at DESC, id DESC LIMIT 26",
        tenant_id,
        since,
        start.0,
        start.1,
    )
    .fetch_all(tx.conn())
    .await?;
    Ok(ids)
}

/// As mais novas de cada ação e, delas, as mais novas. Pedir "qualquer destas ações" de uma vez
/// percorreria o ano inteiro atrás de um assunto raro.
pub async fn by_action(
    tx: &mut TenantTx,
    since: OffsetDateTime,
    start: Point,
    actions: &[String],
) -> Result<Vec<Uuid>, AppError> {
    let tenant_id = tx.tenant_id();
    let ids = sqlx::query_scalar!(
        "SELECT e.id FROM unnest($5::text[]) AS wanted(action)
         CROSS JOIN LATERAL (
           SELECT a.id, a.created_at FROM audit_logs a
           WHERE a.tenant_id = $1 AND a.action = wanted.action
             AND a.created_at >= $2 AND (a.created_at, a.id) < ($3, $4)
           ORDER BY a.created_at DESC, a.id DESC LIMIT 26
         ) e
         ORDER BY e.created_at DESC, e.id DESC LIMIT 26",
        tenant_id,
        since,
        start.0,
        start.1,
        actions,
    )
    .fetch_all(tx.conn())
    .await?;
    Ok(ids)
}

pub async fn by_person(
    tx: &mut TenantTx,
    since: OffsetDateTime,
    start: Point,
    actions: &[String],
    person: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let tenant_id = tx.tenant_id();
    let ids = sqlx::query_scalar!(
        "SELECT e.id FROM unnest($5::text[]) AS wanted(action)
         CROSS JOIN LATERAL (
           SELECT a.id, a.created_at FROM audit_logs a
           WHERE a.tenant_id = $1 AND a.action = wanted.action
             AND a.created_at >= $2 AND (a.created_at, a.id) < ($3, $4)
             AND a.actor_user_id = $6
           ORDER BY a.created_at DESC, a.id DESC LIMIT 26
         ) e
         ORDER BY e.created_at DESC, e.id DESC LIMIT 26",
        tenant_id,
        since,
        start.0,
        start.1,
        actions,
        person,
    )
    .fetch_all(tx.conn())
    .await?;
    Ok(ids)
}

/// Os registros com o que se sabe hoje de cada um.
pub async fn entries(tx: &mut TenantTx, ids: &[Uuid]) -> Result<Vec<AuditEntry>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"SELECT a.id, a.created_at, a.action, a.entity_type, a.changes::text AS changes,
                  who.name AS "by?",
                  person.name AS "person?",
                  c.id AS "customer_id?", c.name AS "customer?",
                  i.id AS "item_id?", i.name AS "item?",
                  b.id AS "budget_id?", b.number AS "budget_number?",
                  p.id AS "proposal_id?", p.version AS "version?", pb.number AS "proposal_number?",
                  old_plan.name AS "old_plan?", new_plan.name AS "new_plan?"
           FROM audit_logs a
           LEFT JOIN users who ON who.id = a.actor_user_id
           LEFT JOIN users person ON a.entity_type = 'user' AND person.id = a.entity_id
           LEFT JOIN customers c ON a.entity_type = 'customer'
             AND c.tenant_id = a.tenant_id AND c.id = a.entity_id
           LEFT JOIN catalog_items i ON a.entity_type = 'catalog_item'
             AND i.tenant_id = a.tenant_id AND i.id = a.entity_id
           LEFT JOIN budgets b ON a.entity_type = 'budget'
             AND b.tenant_id = a.tenant_id AND b.id = a.entity_id
           LEFT JOIN proposals p ON a.entity_type = 'proposal'
             AND p.tenant_id = a.tenant_id AND p.id = a.entity_id
           LEFT JOIN budgets pb ON pb.tenant_id = p.tenant_id AND pb.id = p.budget_id
           LEFT JOIN plans old_plan ON old_plan.key = a.changes->'plan'->>'from'
           LEFT JOIN plans new_plan ON new_plan.key = a.changes->'plan'->>'to'
           WHERE a.tenant_id = $1 AND a.id = ANY ($2)
           ORDER BY a.created_at DESC, a.id DESC"#,
        tenant_id,
        ids,
    )
    .fetch_all(tx.conn())
    .await?;
    let entries = rows.into_iter().map(|row| {
        let changes: Value = row
            .changes
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        let plans = row.old_plan.zip(row.new_plan);
        let details = AuditDetails {
            plan_change: plans.map(|(from, to)| NameChange { from, to }),
            ..AuditDetails::from_stored(&changes)
        };
        let kind = row.entity_type.as_deref().and_then(TargetKind::from_stored);
        let target = kind.map(|kind| AuditTarget {
            kind,
            id: (row.customer_id)
                .or(row.item_id)
                .or(row.budget_id)
                .or(row.proposal_id),
            name: row.customer.or(row.item).or(row.person),
            number: (row.budget_number)
                .or(row.proposal_number)
                .or(details.number),
            version: row.version.or(details.version),
        });
        AuditEntry {
            id: row.id,
            at: row.created_at,
            by: row.by,
            action: TenantAction::parse(&row.action),
            target,
            details,
        }
    });
    Ok(entries.collect())
}

/// Quem já fez algo na empresa. Pula de uma pessoa para a outra no índice, em vez de ler o ano
/// inteiro. Quem não tem mais conta não tem nome e fica de fora.
pub async fn people(tx: &mut TenantTx) -> Result<Vec<(Uuid, AuditPerson)>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"WITH RECURSIVE seen AS (
             (SELECT actor_user_id AS person, id FROM audit_logs
              WHERE tenant_id = $1 AND actor_user_id IS NOT NULL ORDER BY actor_user_id LIMIT 1)
             UNION ALL
             SELECT found.person, found.id FROM seen CROSS JOIN LATERAL (
               SELECT a.actor_user_id AS person, a.id FROM audit_logs a
               WHERE a.tenant_id = $1 AND a.actor_user_id > seen.person
               ORDER BY a.actor_user_id LIMIT 1
             ) found
           )
           SELECT u.id AS user_id, seen.id AS "id!", u.name,
                  NOT EXISTS (SELECT 1 FROM tenant_memberships m
                              WHERE m.tenant_id = $1 AND m.user_id = u.id) AS "former!"
           FROM seen JOIN users u ON u.id = seen.person
           ORDER BY u.name, seen.id"#,
        tenant_id,
    )
    .fetch_all(tx.conn())
    .await?;
    let people = rows.into_iter().map(|row| {
        let person = AuditPerson {
            id: row.id,
            name: row.name,
            former: row.former,
        };
        (row.user_id, person)
    });
    Ok(people.collect())
}
