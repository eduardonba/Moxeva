//! Consultas de orçamentos. Filtram pela empresa além do RLS: são duas barreiras (ADR-0008).

use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use super::{
    calc::{Discount, DiscountKind, Totals},
    dto::{
        BudgetData, BudgetItemData, BudgetQuery, BudgetRow, BudgetState, BudgetSummary,
        HistoryAction, HistoryEvent, TotalChange,
    },
};
use crate::{
    modules::{customers::CustomerRef, tenants::TenantTx},
    shared::{
        error::AppError,
        money::{Money, Quantity},
        pagination::{PAGE_SIZE, offset},
        search,
    },
};

/// Tipo dos eventos de orçamento na auditoria.
pub const ENTITY: &str = "budget";

/// Impede excluir um orçamento que tem proposta.
pub const PROPOSALS_KEY: &str = "proposals_budget_fk";

fn discount_from(
    kind: Option<String>,
    value: Option<Decimal>,
) -> Result<Option<Discount>, AppError> {
    let (Some(kind), Some(value)) = (kind, value) else {
        return Ok(None);
    };
    Ok(Some(Discount {
        kind: DiscountKind::from_stored(&kind)?,
        value: Money::from_stored(value),
    }))
}

/// Título e número. O nome do cliente não é copiado: a busca lê o cadastro dele.
fn search_text(title: &str, number: i32) -> String {
    search::text(title, &[Some(&number.to_string())])
}

/// Todos os orçamentos da empresa, até os arquivados.
pub async fn total(tx: &mut TenantTx) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let total = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM budgets WHERE tenant_id = $1"#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(total)
}

/// Quantos passam pela busca e pelos filtros. Sem filtro de situação, as propostas nem são lidas.
/// Com ele, são lidas de uma vez, com o dia de hoje calculado uma vez só: ir a cada orçamento
/// custaria sete vezes mais.
pub async fn count(tx: &mut TenantTx, query: &BudgetQuery) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let states = query.state.map(|state| state.states());
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!"
           FROM budgets b
           JOIN customers c ON c.tenant_id = b.tenant_id AND c.id = b.customer_id
           LEFT JOIN (
             SELECT DISTINCT ON (p.budget_id) p.budget_id,
                    CASE WHEN p.status <> 'sent' THEN p.status
                         WHEN p.valid_until < (SELECT app_today()) THEN 'expired'
                         WHEN p.first_viewed_at IS NOT NULL THEN 'viewed'
                         ELSE 'sent' END AS state
             FROM proposals p
             WHERE p.tenant_id = $1 AND $7::text[] IS NOT NULL
             ORDER BY p.budget_id,
                      CASE WHEN p.status = 'approved' THEN 0
                           WHEN p.status = 'sent' AND p.valid_until >= (SELECT app_today()) THEN 1
                           WHEN p.status = 'draft' THEN 2 ELSE 3 END,
                      p.version DESC
           ) f ON f.budget_id = b.id
           WHERE b.tenant_id = $1 AND (b.archived_at IS NOT NULL) = $2
             AND ($3::uuid IS NULL OR b.customer_id = $3)
             AND ($7::text[] IS NULL OR coalesce(f.state, 'none') = ANY ($7))
             AND ($4::text IS NULL OR b.number = $6::integer
                  OR strpos(b.search_text, $4) > 0 OR strpos(c.search_text, $4) > 0
                  OR strpos(c.search_text, $5::text) > 0)"#,
        tenant_id,
        query.list.archived,
        query.customer,
        query.list.text(),
        query.list.compact(),
        query.list.number(),
        states.as_deref(),
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(count)
}

/// Do mais novo para o mais antigo. Quem busca `12` vê primeiro o orçamento 12. A situação só é
/// buscada depois de cortar a página: são 25 orçamentos, e não todos.
pub async fn list(
    tx: &mut TenantTx,
    query: &BudgetQuery,
    page: i64,
) -> Result<Vec<BudgetSummary>, AppError> {
    let tenant_id = tx.tenant_id();
    let states = query.state.map(|state| state.states());
    let rows = sqlx::query!(
        r#"SELECT b.id, b.number, b.title, b.valid_until, b.created_at, b.archived AS "archived!",
                  s.state AS "state?",
                  CASE WHEN s.state = 'approved' THEN s.total ELSE b.total END AS "total!",
                  b.customer_id, b.customer_name, b.customer_archived AS "customer_archived!"
           FROM (
             SELECT b.id, b.tenant_id, b.number, b.title, b.total, b.valid_until, b.created_at,
                    b.archived_at IS NOT NULL AS archived, c.id AS customer_id,
                    c.name AS customer_name, c.archived_at IS NOT NULL AS customer_archived
             FROM budgets b
             JOIN customers c ON c.tenant_id = b.tenant_id AND c.id = b.customer_id
             LEFT JOIN (
               SELECT DISTINCT ON (p.budget_id) p.budget_id,
                      CASE WHEN p.status <> 'sent' THEN p.status
                           WHEN p.valid_until < (SELECT app_today()) THEN 'expired'
                           WHEN p.first_viewed_at IS NOT NULL THEN 'viewed'
                           ELSE 'sent' END AS state
               FROM proposals p
               WHERE p.tenant_id = $1 AND $9::text[] IS NOT NULL
               ORDER BY p.budget_id,
                        CASE WHEN p.status = 'approved' THEN 0
                             WHEN p.status = 'sent' AND p.valid_until >= (SELECT app_today()) THEN 1
                             WHEN p.status = 'draft' THEN 2 ELSE 3 END,
                        p.version DESC
             ) f ON f.budget_id = b.id
             WHERE b.tenant_id = $1 AND (b.archived_at IS NOT NULL) = $2
               AND ($3::uuid IS NULL OR b.customer_id = $3)
               AND ($9::text[] IS NULL OR coalesce(f.state, 'none') = ANY ($9))
               AND ($4::text IS NULL OR b.number = $6::integer
                    OR strpos(b.search_text, $4) > 0 OR strpos(c.search_text, $4) > 0
                    OR strpos(c.search_text, $5::text) > 0)
             ORDER BY (b.number = $6::integer) DESC NULLS LAST, b.number DESC
             LIMIT $7 OFFSET $8
           ) b
           LEFT JOIN LATERAL (
             SELECT v.state, v.total
             FROM (SELECT p.version, p.total,
                          proposal_state(p.status, p.valid_until, p.first_viewed_at) AS state
                   FROM proposals p
                   WHERE p.tenant_id = b.tenant_id AND p.budget_id = b.id) v
             ORDER BY CASE v.state WHEN 'approved' THEN 0 WHEN 'sent' THEN 1 WHEN 'viewed' THEN 1
                                   WHEN 'draft' THEN 2 ELSE 3 END, v.version DESC
             LIMIT 1
           ) s ON true
           ORDER BY (b.number = $6::integer) DESC NULLS LAST, b.number DESC"#,
        tenant_id,
        query.list.archived,
        query.customer,
        query.list.text(),
        query.list.compact(),
        query.list.number(),
        PAGE_SIZE,
        offset(page),
        states.as_deref(),
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(BudgetSummary {
                id: row.id,
                number: row.number,
                title: row.title,
                customer: CustomerRef {
                    id: row.customer_id,
                    name: row.customer_name,
                    archived: row.customer_archived,
                },
                total: Money::from_stored(row.total),
                valid_until: row.valid_until,
                state: BudgetState::from_stored(row.state.as_deref())?,
                archived: row.archived,
                created_at: row.created_at,
            })
        })
        .collect()
}

/// São duas consultas. Quem só lê usa uma transação com foto única, e quem grava prende o
/// orçamento antes, com [`lock`]: nos dois casos, o total e os itens são da mesma versão.
pub async fn find(tx: &mut TenantTx, id: Uuid) -> Result<Option<BudgetRow>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query!(
        r#"SELECT b.number, b.title, b.notes, b.valid_until, b.discount_kind, b.discount_value,
                  b.subtotal, b.discount_total, b.total, b.revision,
                  b.archived_at IS NOT NULL AS "archived!", b.created_at, b.updated_at,
                  c.id AS customer_id, c.name AS customer_name,
                  c.archived_at IS NOT NULL AS "customer_archived!"
           FROM budgets b
           JOIN customers c ON c.tenant_id = b.tenant_id AND c.id = b.customer_id
           WHERE b.tenant_id = $1 AND b.id = $2"#,
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    let Some(row) = found else {
        return Ok(None);
    };
    let (items, lines) = items(tx, id).await?;
    Ok(Some(BudgetRow {
        id,
        number: row.number,
        customer: CustomerRef {
            id: row.customer_id,
            name: row.customer_name,
            archived: row.customer_archived,
        },
        data: BudgetData {
            customer_id: row.customer_id,
            title: row.title,
            notes: row.notes,
            valid_until: row.valid_until,
            discount: discount_from(row.discount_kind, row.discount_value)?,
            items,
        },
        totals: Totals {
            lines,
            subtotal: Money::from_stored(row.subtotal),
            discount_total: Money::from_stored(row.discount_total),
            total: Money::from_stored(row.total),
        },
        revision: row.revision,
        archived: row.archived,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }))
}

/// Os itens, na ordem, e o total de cada um.
async fn items(
    tx: &mut TenantTx,
    budget_id: Uuid,
) -> Result<(Vec<BudgetItemData>, Vec<Money>), AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        "SELECT catalog_item_id, name, description, unit, quantity, unit_price, discount_kind,
                discount_value, line_total
         FROM budget_items WHERE tenant_id = $1 AND budget_id = $2
         ORDER BY position",
        tenant_id,
        budget_id,
    )
    .fetch_all(tx.conn())
    .await?;
    let mut items = Vec::with_capacity(rows.len());
    let mut totals = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(BudgetItemData {
            catalog_item_id: row.catalog_item_id,
            name: row.name,
            description: row.description,
            unit: row.unit,
            quantity: Quantity::from_stored(row.quantity),
            unit_price: Money::from_stored(row.unit_price),
            discount: discount_from(row.discount_kind, row.discount_value)?,
        });
        totals.push(Money::from_stored(row.line_total));
    }
    Ok((items, totals))
}

/// Prende o orçamento até o fim da transação e o lê já com o que outra pessoa acabou de gravar.
/// `NO KEY` porque excluir o cliente confere os orçamentos dele: com a trava mais forte, essa
/// exclusão e uma duplicação poderiam esperar uma pela outra.
pub async fn lock(tx: &mut TenantTx, id: Uuid) -> Result<Option<BudgetRow>, AppError> {
    let tenant_id = tx.tenant_id();
    let locked = sqlx::query_scalar!(
        "SELECT id FROM budgets WHERE tenant_id = $1 AND id = $2 FOR NO KEY UPDATE",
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

/// Próximo número da empresa. Quem pede ao mesmo tempo espera aqui, então ninguém repete. É a
/// última trava de toda transação, para dois pedidos nunca esperarem um pelo outro.
pub async fn next_number(tx: &mut TenantTx) -> Result<i32, AppError> {
    let tenant_id = tx.tenant_id();
    let number = sqlx::query_scalar!(
        "INSERT INTO budget_counters (tenant_id, last_number) VALUES ($1, 1)
         ON CONFLICT (tenant_id) DO UPDATE SET last_number = budget_counters.last_number + 1
         RETURNING last_number",
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(number)
}

pub async fn insert(
    tx: &mut TenantTx,
    number: i32,
    data: &BudgetData,
    totals: &Totals,
) -> Result<Uuid, AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO budgets
           (id, tenant_id, number, customer_id, title, notes, valid_until, discount_kind,
            discount_value, subtotal, discount_total, total, search_text, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
        id,
        tenant_id,
        number,
        data.customer_id,
        data.title,
        data.notes,
        data.valid_until,
        data.discount.map(|discount| discount.kind.key()),
        data.discount.map(|discount| discount.value.amount()),
        totals.subtotal.amount(),
        totals.discount_total.amount(),
        totals.total.amount(),
        search_text(&data.title, number),
        user_id,
    )
    .execute(tx.conn())
    .await?;
    insert_items(tx, id, &data.items, &totals.lines).await?;
    Ok(id)
}

/// Grava tudo, menos os itens.
pub async fn update(
    tx: &mut TenantTx,
    id: Uuid,
    number: i32,
    data: &BudgetData,
    totals: &Totals,
) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE budgets
         SET customer_id = $3, title = $4, notes = $5, valid_until = $6, discount_kind = $7,
             discount_value = $8, subtotal = $9, discount_total = $10, total = $11,
             search_text = $12, revision = revision + 1
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        data.customer_id,
        data.title,
        data.notes,
        data.valid_until,
        data.discount.map(|discount| discount.kind.key()),
        data.discount.map(|discount| discount.value.amount()),
        totals.subtotal.amount(),
        totals.discount_total.amount(),
        totals.total.amount(),
        search_text(&data.title, number),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn replace_items(
    tx: &mut TenantTx,
    budget_id: Uuid,
    items: &[BudgetItemData],
    totals: &[Money],
) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "DELETE FROM budget_items WHERE tenant_id = $1 AND budget_id = $2",
        tenant_id,
        budget_id,
    )
    .execute(tx.conn())
    .await?;
    insert_items(tx, budget_id, items, totals).await
}

/// Todos de uma vez, uma lista por coluna: com 200 itens, seriam 200 idas ao banco.
async fn insert_items(
    tx: &mut TenantTx,
    budget_id: Uuid,
    items: &[BudgetItemData],
    totals: &[Money],
) -> Result<(), AppError> {
    if items.is_empty() {
        return Ok(());
    }
    let tenant_id = tx.tenant_id();
    let ids: Vec<Uuid> = items.iter().map(|_| Uuid::now_v7()).collect();
    let catalog: Vec<Option<Uuid>> = items.iter().map(|item| item.catalog_item_id).collect();
    let names: Vec<String> = items.iter().map(|item| item.name.clone()).collect();
    let descriptions: Vec<Option<String>> =
        items.iter().map(|item| item.description.clone()).collect();
    let units: Vec<String> = items.iter().map(|item| item.unit.clone()).collect();
    let quantities: Vec<Decimal> = items.iter().map(|item| item.quantity.amount()).collect();
    let prices: Vec<Decimal> = items.iter().map(|item| item.unit_price.amount()).collect();
    let kinds: Vec<Option<&str>> = items
        .iter()
        .map(|item| item.discount.map(|discount| discount.kind.key()))
        .collect();
    let values: Vec<Option<Decimal>> = items
        .iter()
        .map(|item| item.discount.map(|discount| discount.value.amount()))
        .collect();
    let totals: Vec<Decimal> = totals.iter().map(|total| total.amount()).collect();
    sqlx::query!(
        "INSERT INTO budget_items
           (id, tenant_id, budget_id, position, catalog_item_id, name, description, unit,
            quantity, unit_price, discount_kind, discount_value, line_total)
         SELECT i.id, $1, $2, i.position::smallint, i.catalog_item_id, i.name, i.description,
                i.unit, i.quantity, i.unit_price, i.discount_kind, i.discount_value, i.line_total
         FROM UNNEST($3::uuid[], $4::uuid[], $5::text[], $6::text[], $7::text[], $8::numeric[],
                     $9::numeric[], $10::text[], $11::numeric[], $12::numeric[])
              WITH ORDINALITY
              AS i (id, catalog_item_id, name, description, unit, quantity, unit_price,
                    discount_kind, discount_value, line_total, position)",
        tenant_id,
        budget_id,
        &ids,
        &catalog as _,
        &names,
        &descriptions as _,
        &units,
        &quantities,
        &prices,
        &kinds as _,
        &values as _,
        &totals,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn set_archived(tx: &mut TenantTx, id: Uuid, archived: bool) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE budgets SET archived_at = CASE WHEN $3 THEN now() END
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        archived,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Leva os itens junto.
pub async fn delete(tx: &mut TenantTx, id: Uuid) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "DELETE FROM budgets WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn exists(tx: &mut TenantTx, id: Uuid) -> Result<bool, AppError> {
    let tenant_id = tx.tenant_id();
    let exists = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM budgets WHERE tenant_id = $1 AND id = $2) AS "exists!""#,
        tenant_id,
        id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(exists)
}

/// Grava no histórico, que dura tanto quanto o orçamento. Quem fez é quem abriu a transação.
pub async fn add_event(
    tx: &mut TenantTx,
    id: Uuid,
    action: HistoryAction,
    changes: Option<&Value>,
) -> Result<(), AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    sqlx::query!(
        "INSERT INTO budget_events (id, tenant_id, budget_id, type, actor_user_id, changes)
         VALUES ($1, $2, $3, $4, $5, $6::text::jsonb)",
        Uuid::now_v7(),
        tenant_id,
        id,
        action.kind(),
        user_id,
        changes.map(Value::to_string),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn count_events(tx: &mut TenantTx, id: Uuid) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM budget_events
           WHERE tenant_id = $1 AND budget_id = $2"#,
        tenant_id,
        id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(count)
}

/// O que cada evento guarda. Na duplicação, `total` é um valor só, e não uma
/// mudança.
#[derive(Default, Deserialize)]
struct Changes {
    #[serde(default)]
    fields: Vec<String>,
    total: Option<Value>,
    copied_from: Option<i32>,
}

/// Do mais novo para o mais antigo.
pub async fn history(
    tx: &mut TenantTx,
    id: Uuid,
    page: i64,
) -> Result<Vec<HistoryEvent>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"SELECT e.type AS kind, e.changes::text AS changes, e.created_at, u.name AS "by?"
           FROM budget_events e LEFT JOIN users u ON u.id = e.actor_user_id
           WHERE e.tenant_id = $1 AND e.budget_id = $2
           ORDER BY e.created_at DESC, e.id DESC
           LIMIT $3 OFFSET $4"#,
        tenant_id,
        id,
        PAGE_SIZE,
        offset(page),
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            let action = HistoryAction::ALL
                .into_iter()
                .find(|action| action.kind() == row.kind)
                .ok_or(AppError::Internal("evento desconhecido no histórico"))?;
            let changes = match row.changes {
                Some(json) => serde_json::from_str(&json)
                    .map_err(|_| AppError::Internal("mudança ilegível no histórico"))?,
                None => Changes::default(),
            };
            Ok(HistoryEvent {
                action,
                by: row.by,
                at: row.created_at,
                fields: changes.fields,
                total: changes
                    .total
                    .and_then(|total| serde_json::from_value::<TotalChange>(total).ok()),
                copied_from: changes.copied_from,
            })
        })
        .collect()
}
