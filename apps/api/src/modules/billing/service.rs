use std::cmp::Ordering;

use serde_json::{Value, json};
use time::Date;

use super::{
    dto::{NextPlan, Plan, Subscription},
    repo,
};
use crate::{
    app::AppState,
    modules::tenants::{
        TenantTx,
        access::{Authorized, BillingManage, Member},
    },
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::{AppError, FieldError},
        request::RequestContext,
    },
};

const UNLISTED: AppError = AppError::Internal("plano fora da lista");

pub fn unknown_plan() -> AppError {
    AppError::Validation(vec![FieldError::new(
        "plan",
        "unknown",
        "Escolha um plano da lista.",
    )])
}

pub async fn plans(state: &AppState) -> Result<Vec<Plan>, AppError> {
    let mut conn = state.db.acquire().await?;
    repo::plans(&mut conn).await
}

pub async fn read(state: &AppState, access: &Authorized<Member>) -> Result<Subscription, AppError> {
    let mut tx = access.snapshot(&state.db).await?;
    let plans = repo::plans(tx.conn()).await?;
    let subscription = subscription(&mut tx, &plans).await?;
    tx.commit().await?;
    Ok(subscription)
}

async fn subscription(tx: &mut TenantTx, plans: &[Plan]) -> Result<Subscription, AppError> {
    let current = repo::current(tx).await?;
    let find = |key: &str| plans.iter().find(|plan| plan.key == key).ok_or(UNLISTED);
    let next = match current.next {
        Some((plan, on)) => Some(NextPlan {
            name: find(&plan)?.name.clone(),
            plan,
            on,
        }),
        None => None,
    };
    Ok(Subscription {
        plan: find(&current.plan)?.clone(),
        usage: repo::usage(tx).await?,
        next,
        next_month: current.next_month,
    })
}

/// Um plano maior vale na hora. Um menor, no próximo dia 1º, e até lá dá para desistir. Pedir o
/// atual é desistir. Repetir um pedido não muda nem registra nada.
pub async fn change(
    state: &AppState,
    access: &Authorized<BillingManage>,
    wanted: &str,
) -> Result<Subscription, AppError> {
    let context = &access.session.context;
    let mut tx = access.begin(&state.db).await?;
    // Do menor para o maior: a posição diz se a troca sobe ou desce.
    let plans = repo::plans(tx.conn()).await?;
    let position = |key: &str| plans.iter().position(|plan| plan.key == key);
    let to = position(wanted).ok_or_else(unknown_plan)?;
    repo::lock(&mut tx).await?;
    let current = repo::current(&mut tx).await?;
    let from = position(&current.plan).ok_or(UNLISTED)?;
    match to.cmp(&from) {
        Ordering::Greater => {
            repo::save(&mut tx, wanted, None).await?;
            let action = TenantAction::PlanChanged;
            record(
                &mut tx,
                state,
                context,
                action,
                (&current.plan, wanted),
                None,
            )
            .await?;
        }
        Ordering::Less => {
            let on = current.next_month;
            if current.next.as_ref() != Some(&(wanted.to_owned(), on)) {
                repo::save(&mut tx, &current.plan, Some((wanted, on))).await?;
                let action = TenantAction::PlanChangeScheduled;
                let plans = (current.plan.as_str(), wanted);
                record(&mut tx, state, context, action, plans, Some(on)).await?;
            }
        }
        Ordering::Equal => give_up(&mut tx, state, context, &current).await?,
    }
    let subscription = subscription(&mut tx, &plans).await?;
    tx.commit().await?;
    Ok(subscription)
}

/// Desiste da troca marcada. Sem uma, não muda nem registra nada.
pub async fn cancel(state: &AppState, access: &Authorized<BillingManage>) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    repo::lock(&mut tx).await?;
    let current = repo::current(&mut tx).await?;
    give_up(&mut tx, state, &access.session.context, &current).await?;
    tx.commit().await
}

async fn give_up(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    current: &repo::Current,
) -> Result<(), AppError> {
    let Some((next, _)) = &current.next else {
        return Ok(());
    };
    repo::save(tx, &current.plan, None).await?;
    let action = TenantAction::PlanChangeCanceled;
    record(tx, state, context, action, (&current.plan, next), None).await
}

async fn record(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    action: TenantAction,
    (from, to): (&str, &str),
    on: Option<Date>,
) -> Result<(), AppError> {
    let mut changes = json!({ "plan": { "from": from, "to": to } });
    if let Some(on) = on {
        changes["on"] = Value::String(on.to_string());
    }
    let event = AuditEvent {
        action: action.into(),
        actor: Some(tx.user_id()),
        entity: Some(("tenant", tx.tenant_id())),
        changes: Some(changes),
    };
    audit::record(tx.conn(), &state.settings, context, event).await
}
