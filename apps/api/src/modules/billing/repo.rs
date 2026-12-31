//! Filtram pela empresa além do RLS: são duas barreiras (ADR-0008).

use sqlx::PgConnection;
use time::Date;

use super::dto::{Plan, Usage};
use crate::{
    modules::tenants::TenantTx,
    shared::{error::AppError, money::Money},
};

/// Do menor para o maior.
pub async fn plans(conn: &mut PgConnection) -> Result<Vec<Plan>, AppError> {
    let rows = sqlx::query!(
        "SELECT key, name, price_monthly, max_members, max_customers, max_proposals_month
         FROM plans ORDER BY position",
    )
    .fetch_all(conn)
    .await?;
    let plans = rows.into_iter().map(|row| Plan {
        key: row.key,
        name: row.name,
        price_monthly: Money::from_stored(row.price_monthly),
        max_members: row.max_members,
        max_customers: row.max_customers,
        max_proposals_month: row.max_proposals_month,
    });
    Ok(plans.collect())
}

/// O que vale hoje. Uma troca que já venceu aparece como o plano atual.
pub struct Current {
    pub plan: String,
    pub next: Option<(String, Date)>,
    pub next_month: Date,
}

const MISSING: AppError = AppError::Internal("empresa sem assinatura");

pub async fn current(tx: &mut TenantTx) -> Result<Current, AppError> {
    let tenant_id = tx.tenant_id();
    let row = sqlx::query!(
        r#"SELECT current_plan(plan_key, next_plan_key, next_plan_on) AS "plan!",
                  next_plan_key AS next_plan, next_plan_on AS next_on,
                  next_plan_on <= app_today() AS due,
                  (date_trunc('month', app_today()::timestamp) + interval '1 month')::date
                    AS "next_month!"
           FROM subscriptions WHERE tenant_id = $1"#,
        tenant_id,
    )
    .fetch_optional(tx.conn())
    .await?
    .ok_or(MISSING)?;
    Ok(Current {
        plan: row.plan,
        next: row
            .next_plan
            .zip(row.next_on)
            .filter(|_| row.due != Some(true)),
        next_month: row.next_month,
    })
}

/// Prende a assinatura até o fim da transação. É sempre a última trava: quem prende a empresa, um
/// cliente ou um orçamento faz isso antes. O que vier depois precisa ser lido em outra consulta: na
/// mesma, o PostgreSQL usaria os dados de antes da espera.
pub async fn lock(tx: &mut TenantTx) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "SELECT tenant_id FROM subscriptions WHERE tenant_id = $1 FOR NO KEY UPDATE",
        tenant_id,
    )
    .fetch_optional(tx.conn())
    .await?
    .ok_or(MISSING)?;
    Ok(())
}

/// O que o plano que vale hoje permite.
pub struct Limits {
    pub plan: String,
    /// Não há outro acima dele.
    pub largest: bool,
    pub members: i32,
    pub customers: i32,
    pub proposals: Option<i32>,
}

pub async fn limits(tx: &mut TenantTx) -> Result<Limits, AppError> {
    let tenant_id = tx.tenant_id();
    let row = sqlx::query!(
        r#"SELECT p.name, p.max_members, p.max_customers, p.max_proposals_month,
                  NOT EXISTS (SELECT 1 FROM plans WHERE position > p.position) AS "largest!"
           FROM subscriptions s
           JOIN plans p ON p.key = current_plan(s.plan_key, s.next_plan_key, s.next_plan_on)
           WHERE s.tenant_id = $1"#,
        tenant_id,
    )
    .fetch_optional(tx.conn())
    .await?
    .ok_or(MISSING)?;
    Ok(Limits {
        plan: row.name,
        largest: row.largest,
        members: row.max_members,
        customers: row.max_customers,
        proposals: row.max_proposals_month,
    })
}

pub async fn save(
    tx: &mut TenantTx,
    plan: &str,
    next: Option<(&str, Date)>,
) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    let (next_plan, next_on) = next.unzip();
    sqlx::query!(
        "UPDATE subscriptions SET plan_key = $2, next_plan_key = $3, next_plan_on = $4
         WHERE tenant_id = $1",
        tenant_id,
        plan,
        next_plan,
        next_on,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn usage(tx: &mut TenantTx) -> Result<Usage, AppError> {
    let people = people(tx).await?;
    Ok(Usage {
        members: people.joined + people.invited,
        customers: customers(tx).await?,
        proposals: proposals(tx).await?,
    })
}

pub struct People {
    pub joined: i64,
    /// Convites que ainda podem ser aceitos. Um vencido não ocupa vaga.
    pub invited: i64,
}

pub async fn people(tx: &mut TenantTx) -> Result<People, AppError> {
    let tenant_id = tx.tenant_id();
    let row = sqlx::query!(
        r#"SELECT (SELECT count(*) FROM tenant_memberships WHERE tenant_id = $1) AS "joined!",
                  (SELECT count(*) FROM tenant_invitations
                   WHERE tenant_id = $1 AND accepted_at IS NULL AND revoked_at IS NULL
                     AND expires_at > now()) AS "invited!""#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(People {
        joined: row.joined,
        invited: row.invited,
    })
}

/// Sem os arquivados.
pub async fn customers(tx: &mut TenantTx) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM customers
           WHERE tenant_id = $1 AND archived_at IS NULL"#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(count)
}

/// Orçamentos enviados pela primeira vez neste mês, em São Paulo. O primeiro envio é sempre o da
/// versão 1: só cabe um rascunho por orçamento, e uma proposta enviada não se exclui. As datas ficam
/// em `SELECT` à parte para serem calculadas uma vez, e não a cada linha.
pub async fn proposals(tx: &mut TenantTx) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM proposals
           WHERE tenant_id = $1 AND version = 1
             AND sent_at >= (SELECT date_trunc('month', app_today()::timestamp)
                                    AT TIME ZONE 'America/Sao_Paulo')
             AND sent_at < (SELECT (date_trunc('month', app_today()::timestamp)
                                    + interval '1 month') AT TIME ZONE 'America/Sao_Paulo')"#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(count)
}
