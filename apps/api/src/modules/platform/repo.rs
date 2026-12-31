//! O que a administração lê e grava, com a role `app_admin`. O banco só dá a ela estas colunas: uma
//! consulta que peça outra falha.

use serde_json::Value;
use sqlx::PgConnection;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::dto::{
    PlanChange, PlatformAuditEntry, PlatformAuditTenant, PlatformOwner, TenantState, TenantsQuery,
};
use crate::{
    modules::{billing::Usage, tenants::SuspensionReason},
    shared::{
        audit::PlatformAction,
        error::AppError,
        pagination::{PAGE_SIZE, offset},
        search::normalize,
    },
};

/// O que foi digitado, como cada coluna o guarda: o endereço tem hífen no lugar do espaço.
fn needles(query: &TenantsQuery) -> (Option<&str>, Option<String>) {
    let text = query.needle.as_ref().map(|needle| needle.text.as_str());
    (text, text.map(|text| text.replace(' ', "-")))
}

/// Quantas passam pela busca e pelos filtros. A condição é a mesma de [`page`].
pub async fn count(conn: &mut PgConnection, query: &TenantsQuery) -> Result<i64, AppError> {
    let (text, slug) = needles(query);
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!"
           FROM tenants t
           JOIN subscriptions s ON s.tenant_id = t.id
           LEFT JOIN tenant_blocks b ON b.tenant_id = t.id AND b.kind = 'suspended'
           WHERE ($1::text IS NULL
                  OR strpos(translate(lower(t.name), 'áàâãäéèêëíìîïóòôõöúùûüçñ',
                                      'aaaaaeeeeiiiiooooouuuucn'), $1) > 0
                  OR strpos(t.slug, $2::text) > 0
                  OR EXISTS (SELECT 1 FROM tenant_memberships m JOIN users u ON u.id = m.user_id
                             WHERE m.tenant_id = t.id AND m.role_key = 'owner'
                               AND strpos(lower(u.email::text), $1) > 0))
             AND ($3::text IS NULL
                  OR current_plan(s.plan_key, s.next_plan_key, s.next_plan_on) = $3)
             AND ($4::bool IS NULL OR (b.tenant_id IS NOT NULL) = $4)"#,
        text,
        slug,
        query.plan.as_deref(),
        query.state.map(|state| state == TenantState::Suspended),
    )
    .fetch_one(conn)
    .await?;
    Ok(count)
}

/// As desta página, da mais nova para a mais antiga. Só escolhe: contar o uso de todas para mostrar
/// 25 custaria a tabela inteira de cada uma.
pub async fn page(
    conn: &mut PgConnection,
    query: &TenantsQuery,
    page: i64,
) -> Result<Vec<Uuid>, AppError> {
    let (text, slug) = needles(query);
    let ids = sqlx::query_scalar!(
        "SELECT t.id
         FROM tenants t
         JOIN subscriptions s ON s.tenant_id = t.id
         LEFT JOIN tenant_blocks b ON b.tenant_id = t.id AND b.kind = 'suspended'
         WHERE ($1::text IS NULL
                OR strpos(translate(lower(t.name), 'áàâãäéèêëíìîïóòôõöúùûüçñ',
                                    'aaaaaeeeeiiiiooooouuuucn'), $1) > 0
                OR strpos(t.slug, $2::text) > 0
                OR EXISTS (SELECT 1 FROM tenant_memberships m JOIN users u ON u.id = m.user_id
                           WHERE m.tenant_id = t.id AND m.role_key = 'owner'
                             AND strpos(lower(u.email::text), $1) > 0))
           AND ($3::text IS NULL
                OR current_plan(s.plan_key, s.next_plan_key, s.next_plan_on) = $3)
           AND ($4::bool IS NULL OR (b.tenant_id IS NOT NULL) = $4)
         ORDER BY t.created_at DESC, t.id DESC
         LIMIT $5 OFFSET $6",
        text,
        slug,
        query.plan.as_deref(),
        query.state.map(|state| state == TenantState::Suspended),
        PAGE_SIZE,
        offset(page),
    )
    .fetch_all(conn)
    .await?;
    Ok(ids)
}

pub async fn find(conn: &mut PgConnection, slug: &str) -> Result<Uuid, AppError> {
    sqlx::query_scalar!("SELECT id FROM tenants WHERE slug = $1", slug)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound)
}

/// Uma empresa como está no banco, ainda sem os nomes dos planos.
pub struct Row {
    pub slug: String,
    pub name: String,
    pub created_at: OffsetDateTime,
    pub plan: String,
    pub next: Option<(String, Date)>,
    pub usage: Usage,
    pub suspension: Option<(OffsetDateTime, String)>,
    pub owners: Vec<PlatformOwner>,
}

/// As empresas com o uso, contado com as regras de `billing::repo`, e os Donos. Na ordem da lista.
pub async fn load(conn: &mut PgConnection, ids: &[Uuid]) -> Result<Vec<Row>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT t.slug, t.name, t.created_at,
                  current_plan(s.plan_key, s.next_plan_key, s.next_plan_on) AS "plan!",
                  s.next_plan_key AS next_plan, s.next_plan_on AS next_on,
                  s.next_plan_on <= app_today() AS due,
                  b.since AS "since?", b.reason AS "reason?",
                  (SELECT count(*) FROM tenant_memberships m WHERE m.tenant_id = t.id)
                    + (SELECT count(*) FROM tenant_invitations i
                       WHERE i.tenant_id = t.id AND i.accepted_at IS NULL AND i.revoked_at IS NULL
                         AND i.expires_at > now()) AS "members!",
                  (SELECT count(*) FROM customers c
                   WHERE c.tenant_id = t.id AND c.archived_at IS NULL) AS "customers!",
                  (SELECT count(*) FROM proposals p
                   WHERE p.tenant_id = t.id AND p.version = 1
                     AND p.sent_at >= (SELECT date_trunc('month', app_today()::timestamp)
                                              AT TIME ZONE 'America/Sao_Paulo')
                     AND p.sent_at < (SELECT (date_trunc('month', app_today()::timestamp)
                                              + interval '1 month')
                                             AT TIME ZONE 'America/Sao_Paulo')) AS "proposals!",
                  ARRAY(SELECT u.name FROM tenant_memberships m JOIN users u ON u.id = m.user_id
                        WHERE m.tenant_id = t.id AND m.role_key = 'owner'
                        ORDER BY u.id) AS "names!",
                  ARRAY(SELECT u.email::text FROM tenant_memberships m
                        JOIN users u ON u.id = m.user_id
                        WHERE m.tenant_id = t.id AND m.role_key = 'owner'
                        ORDER BY u.id) AS "emails!"
           FROM tenants t
           JOIN subscriptions s ON s.tenant_id = t.id
           LEFT JOIN tenant_blocks b ON b.tenant_id = t.id AND b.kind = 'suspended'
           WHERE t.id = ANY ($1)
           ORDER BY t.created_at DESC, t.id DESC"#,
        ids,
    )
    .fetch_all(conn)
    .await?;
    let owners = |names: Vec<String>, emails: Vec<String>| {
        let pairs = names.into_iter().zip(emails);
        let mut owners: Vec<_> = pairs
            .map(|(name, email)| PlatformOwner { name, email })
            .collect();
        owners.sort_by_cached_key(|owner| normalize(&owner.name));
        owners
    };
    let rows = rows.into_iter().map(|row| Row {
        slug: row.slug,
        name: row.name,
        created_at: row.created_at,
        plan: row.plan,
        next: row
            .next_plan
            .zip(row.next_on)
            .filter(|_| row.due != Some(true)),
        usage: Usage {
            members: row.members,
            customers: row.customers,
            proposals: row.proposals,
        },
        suspension: row.since.zip(row.reason),
        owners: owners(row.names, row.emails),
    });
    Ok(rows.collect())
}

/// Uma mudança por vez na empresa, também entre a administração e o Dono: prende a assinatura, como
/// a troca de plano dele. O que vier depois precisa ser lido em outra consulta.
pub async fn lock(conn: &mut PgConnection, tenant_id: Uuid) -> Result<(), AppError> {
    sqlx::query!(
        "SELECT tenant_id FROM subscriptions WHERE tenant_id = $1 FOR NO KEY UPDATE",
        tenant_id,
    )
    .fetch_one(conn)
    .await?;
    Ok(())
}

/// O plano que vale hoje.
pub async fn plan(conn: &mut PgConnection, tenant_id: Uuid) -> Result<String, AppError> {
    let plan = sqlx::query_scalar!(
        r#"SELECT current_plan(plan_key, next_plan_key, next_plan_on) AS "plan!"
           FROM subscriptions WHERE tenant_id = $1"#,
        tenant_id,
    )
    .fetch_one(conn)
    .await?;
    Ok(plan)
}

/// Sem troca marcada.
pub async fn save_plan(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    plan: &str,
) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE subscriptions SET plan_key = $2, next_plan_key = NULL, next_plan_on = NULL
         WHERE tenant_id = $1",
        tenant_id,
        plan,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Por que está suspensa. Vazio se não está.
pub async fn suspended_for(
    conn: &mut PgConnection,
    tenant_id: Uuid,
) -> Result<Option<SuspensionReason>, AppError> {
    let reason = sqlx::query_scalar!(
        "SELECT reason FROM tenant_blocks WHERE tenant_id = $1 AND kind = 'suspended'",
        tenant_id,
    )
    .fetch_optional(conn)
    .await?;
    reason
        .map(|reason| SuspensionReason::from_stored(&reason))
        .transpose()
}

/// Suspende ou, se já está suspensa, só troca o motivo: a data continua.
pub async fn suspend(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    reason: SuspensionReason,
) -> Result<(), AppError> {
    sqlx::query!(
        "INSERT INTO tenant_blocks (tenant_id, kind, reason) VALUES ($1, 'suspended', $2)
         ON CONFLICT (tenant_id, kind) DO UPDATE SET reason = excluded.reason",
        tenant_id,
        reason.key(),
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn reactivate(conn: &mut PgConnection, tenant_id: Uuid) -> Result<(), AppError> {
    sqlx::query!(
        "DELETE FROM tenant_blocks WHERE tenant_id = $1 AND kind = 'suspended'",
        tenant_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn count_audit(conn: &mut PgConnection) -> Result<i64, AppError> {
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM audit_logs
           WHERE tenant_id IS NULL AND starts_with(action, 'platform.')"#,
    )
    .fetch_one(conn)
    .await?;
    Ok(count)
}

/// Escolhe os 25 e só então procura os nomes.
pub async fn audit(
    conn: &mut PgConnection,
    page: i64,
) -> Result<Vec<PlatformAuditEntry>, AppError> {
    let rows = sqlx::query!(
        r#"WITH picked AS (
             SELECT id, created_at, action, changes, actor_user_id, entity_type, entity_id
             FROM audit_logs
             WHERE tenant_id IS NULL AND starts_with(action, 'platform.')
             ORDER BY created_at DESC, id DESC LIMIT $1 OFFSET $2
           )
           SELECT a.created_at, a.action, a.changes::text AS changes,
                  who.name AS "by?", person.name AS "person?",
                  t.slug AS "slug?", t.name AS "tenant?",
                  old_plan.name AS "old_plan?", new_plan.name AS "new_plan?"
           FROM picked a
           LEFT JOIN users who ON who.id = a.actor_user_id
           LEFT JOIN users person ON a.entity_type = 'user' AND person.id = a.entity_id
           LEFT JOIN tenants t ON a.entity_type = 'tenant' AND t.id = a.entity_id
           LEFT JOIN plans old_plan ON old_plan.key = a.changes->'plan'->>'from'
           LEFT JOIN plans new_plan ON new_plan.key = a.changes->'plan'->>'to'
           ORDER BY a.created_at DESC, a.id DESC"#,
        PAGE_SIZE,
        offset(page),
    )
    .fetch_all(conn)
    .await?;
    let entries = rows.into_iter().map(|row| {
        let changes: Value = row
            .changes
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        let reason = |stored: &Value| stored.as_str().and_then(SuspensionReason::parse);
        let stored = &changes["reason"];
        PlatformAuditEntry {
            at: row.created_at,
            by: row.by,
            action: PlatformAction::parse(&row.action),
            person: row.person,
            tenant: row
                .slug
                .zip(row.tenant)
                .map(|(slug, name)| PlatformAuditTenant { slug, name }),
            plan_change: row
                .old_plan
                .zip(row.new_plan)
                .map(|(from, to)| PlanChange { from, to }),
            reason: reason(stored).or_else(|| reason(&stored["to"])),
            previous_reason: reason(&stored["from"]),
        }
    });
    Ok(entries.collect())
}
