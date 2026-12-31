use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    access::PlatformAdmin,
    dto::{PlatformAuditEntry, PlatformSuspension, PlatformTenant, TenantsQuery},
    repo,
};
use crate::{
    app::AppState,
    modules::{
        billing::{self, NextPlan, Plan},
        tenants::SuspensionReason,
    },
    shared::{
        audit::{self, PlatformAction, PlatformEvent},
        error::{AppError, FieldError},
        pagination::{Page, PageQuery},
    },
};

/// Com uma foto única do banco: o total e a página contam a mesma história.
const SNAPSHOT: &str = "BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY";

pub async fn list(
    admin: &PlatformAdmin,
    query: &TenantsQuery,
) -> Result<Page<PlatformTenant>, AppError> {
    let mut tx = admin.db.begin_with(SNAPSHOT).await?;
    let plans = billing::plans(&mut tx).await?;
    if let Some(wanted) = &query.plan
        && plans.iter().all(|plan| plan.key != *wanted)
    {
        return Err(billing::unknown_plan());
    }
    let total = repo::count(&mut tx, query).await?;
    let page = query.page.within(total);
    let ids = repo::page(&mut tx, query, page).await?;
    let tenants = tenants(&mut tx, &plans, &ids).await?;
    tx.commit().await?;
    Ok(Page::new(tenants, page, total))
}

async fn tenants(
    conn: &mut PgConnection,
    plans: &[Plan],
    ids: &[Uuid],
) -> Result<Vec<PlatformTenant>, AppError> {
    let find = |key: &str| {
        let found = plans.iter().find(|plan| plan.key == key).cloned();
        found.ok_or(AppError::Internal("plano fora da lista"))
    };
    let rows = repo::load(conn, ids).await?;
    let tenants = rows.into_iter().map(|row| {
        let next_plan = row.next.map(|(plan, on)| {
            let name = find(&plan)?.name;
            Ok::<_, AppError>(NextPlan { plan, name, on })
        });
        let suspension = row.suspension.map(|(since, reason)| {
            let reason = SuspensionReason::from_stored(&reason)?;
            Ok::<_, AppError>(PlatformSuspension { since, reason })
        });
        Ok(PlatformTenant {
            slug: row.slug,
            name: row.name,
            created_at: row.created_at,
            plan: find(&row.plan)?,
            next_plan: next_plan.transpose()?,
            usage: row.usage,
            suspension: suspension.transpose()?,
            owners: row.owners,
        })
    });
    tenants.collect()
}

async fn tenant(conn: &mut PgConnection, id: Uuid) -> Result<PlatformTenant, AppError> {
    let plans = billing::plans(conn).await?;
    let mut found = tenants(conn, &plans, &[id]).await?;
    found.pop().ok_or(AppError::NotFound)
}

/// Registra antes de responder: sem o registro, a empresa não abre.
pub async fn open(
    state: &AppState,
    admin: &PlatformAdmin,
    slug: &str,
) -> Result<PlatformTenant, AppError> {
    let mut tx = admin.db.begin().await?;
    let id = repo::find(&mut tx, slug).await?;
    let tenant = tenant(&mut tx, id).await?;
    let action = PlatformAction::TenantViewed;
    record(&mut tx, state, admin, action, id, None).await?;
    tx.commit().await?;
    Ok(tenant)
}

pub async fn change_plan(
    state: &AppState,
    admin: &PlatformAdmin,
    slug: &str,
    wanted: &str,
) -> Result<PlatformTenant, AppError> {
    let mut tx = admin.db.begin().await?;
    let id = repo::find(&mut tx, slug).await?;
    let plans = billing::plans(&mut tx).await?;
    if plans.iter().all(|plan| plan.key != wanted) {
        return Err(billing::unknown_plan());
    }
    repo::lock(&mut tx, id).await?;
    let current = repo::plan(&mut tx, id).await?;
    if current != wanted {
        repo::save_plan(&mut tx, id, wanted).await?;
        let action = PlatformAction::PlanChanged;
        let changes = json!({ "plan": { "from": current, "to": wanted } });
        record(&mut tx, state, admin, action, id, Some(changes.clone())).await?;
        audit::record_for_tenant(&mut tx, id, action, Some(changes)).await?;
    }
    let tenant = tenant(&mut tx, id).await?;
    tx.commit().await?;
    Ok(tenant)
}

/// A empresa passa a só ler. Suspensa de novo por outro motivo, só o motivo muda; pelo mesmo, nada.
pub async fn suspend(
    state: &AppState,
    admin: &PlatformAdmin,
    slug: &str,
    reason: &str,
) -> Result<(), AppError> {
    let reason = SuspensionReason::parse(reason).ok_or_else(|| {
        AppError::Validation(vec![FieldError::new(
            "reason",
            "unknown",
            "Escolha um motivo da lista.",
        )])
    })?;
    let mut tx = admin.db.begin().await?;
    let id = repo::find(&mut tx, slug).await?;
    repo::lock(&mut tx, id).await?;
    let current = repo::suspended_for(&mut tx, id).await?;
    let changes = match current {
        Some(current) if current == reason => return Ok(()),
        Some(current) => json!({ "reason": { "from": current, "to": reason } }),
        None => json!({ "reason": reason }),
    };
    repo::suspend(&mut tx, id, reason).await?;
    let action = PlatformAction::TenantSuspended;
    record(&mut tx, state, admin, action, id, Some(changes)).await?;
    // A empresa vê que o motivo mudou, e não de qual para qual: um dos dois pode ser sigiloso.
    let mut shown = serde_json::Map::new();
    if let Some(reason) = reason.shown() {
        shown.insert("reason".into(), json!(reason));
    }
    if current.is_some() {
        shown.insert("changed".into(), true.into());
    }
    let shown = (!shown.is_empty()).then_some(Value::Object(shown));
    audit::record_for_tenant(&mut tx, id, action, shown).await?;
    Ok(tx.commit().await?)
}

pub async fn reactivate(
    state: &AppState,
    admin: &PlatformAdmin,
    slug: &str,
) -> Result<(), AppError> {
    let mut tx = admin.db.begin().await?;
    let id = repo::find(&mut tx, slug).await?;
    repo::lock(&mut tx, id).await?;
    if repo::suspended_for(&mut tx, id).await?.is_none() {
        return Ok(());
    }
    repo::reactivate(&mut tx, id).await?;
    let action = PlatformAction::TenantReactivated;
    record(&mut tx, state, admin, action, id, None).await?;
    audit::record_for_tenant(&mut tx, id, action, None).await?;
    Ok(tx.commit().await?)
}

async fn record(
    conn: &mut PgConnection,
    state: &AppState,
    admin: &PlatformAdmin,
    action: PlatformAction,
    tenant_id: Uuid,
    changes: Option<Value>,
) -> Result<(), AppError> {
    let event = PlatformEvent {
        action,
        actor: Some(admin.user.id),
        entity: Some(("tenant", tenant_id)),
        changes,
    };
    audit::record_platform(conn, Some((&state.settings, &admin.context)), event).await
}

pub async fn audit(
    admin: &PlatformAdmin,
    query: PageQuery,
) -> Result<Page<PlatformAuditEntry>, AppError> {
    let mut tx = admin.db.begin_with(SNAPSHOT).await?;
    let total = repo::count_audit(&mut tx).await?;
    let page = query.within(total);
    let entries = repo::audit(&mut tx, page).await?;
    tx.commit().await?;
    Ok(Page::new(entries, page, total))
}
