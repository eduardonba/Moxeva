//! Consultas do catálogo. Filtram pela empresa além do RLS: são duas barreiras (ADR-0008).

use rust_decimal::Decimal;
use time::OffsetDateTime;
use uuid::Uuid;

use super::dto::{CatalogItem, CatalogItemData, CatalogKind};
use crate::{
    modules::tenants::TenantTx,
    shared::{
        error::{AppError, Existing},
        money::Money,
        pagination::{ListQuery, PAGE_SIZE, offset},
        search,
    },
};

/// Índice que impede dois itens da empresa com o mesmo código.
pub const CODE_INDEX: &str = "catalog_items_code_idx";

/// Chave que impede excluir um item que está num orçamento.
pub const BUDGET_KEY: &str = "budget_items_catalog_fk";

/// Linha como vem do banco, com o tipo ainda em texto.
struct Row {
    id: Uuid,
    kind: String,
    code: Option<String>,
    name: String,
    description: Option<String>,
    unit: String,
    unit_price: Decimal,
    revision: i32,
    archived: bool,
    in_use: bool,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl TryFrom<Row> for CatalogItem {
    type Error = AppError;

    fn try_from(row: Row) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            data: CatalogItemData {
                kind: CatalogKind::from_stored(&row.kind)?,
                code: row.code,
                name: row.name,
                description: row.description,
                unit: row.unit,
                unit_price: Money::from_stored(row.unit_price),
            },
            revision: row.revision,
            archived: row.archived,
            in_use: row.in_use,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

fn search_text(data: &CatalogItemData) -> String {
    search::text(&data.name, &[data.code.as_deref()])
}

/// Todos os itens da empresa, até os arquivados.
pub async fn total(tx: &mut TenantTx) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let total = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM catalog_items WHERE tenant_id = $1"#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(total)
}

/// Quantos passam pela busca e pelos filtros. A pontuação conta: `1/4` e `14` são medidas
/// diferentes.
pub async fn count(tx: &mut TenantTx, query: &ListQuery<CatalogKind>) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM catalog_items
           WHERE tenant_id = $1 AND (archived_at IS NOT NULL) = $2
             AND ($3::text IS NULL OR kind = $3)
             AND ($4::text IS NULL OR strpos(search_text, $4) > 0)"#,
        tenant_id,
        query.archived,
        query.kind.map(CatalogKind::key),
        query.text(),
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(count)
}

/// Em ordem alfabética, sem contar acentos nem maiúsculas. O identificador desempata.
pub async fn list(
    tx: &mut TenantTx,
    query: &ListQuery<CatalogKind>,
    page: i64,
) -> Result<Vec<CatalogItem>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT id, kind, code, name, description, unit, unit_price, revision,
                  archived_at IS NOT NULL AS "archived!", created_at, updated_at,
                  EXISTS (SELECT 1 FROM budget_items b
                          WHERE b.tenant_id = $1 AND b.catalog_item_id = catalog_items.id)
                    AS "in_use!"
           FROM catalog_items
           WHERE tenant_id = $1 AND (archived_at IS NOT NULL) = $2
             AND ($3::text IS NULL OR kind = $3)
             AND ($4::text IS NULL OR strpos(search_text, $4) > 0)
           ORDER BY search_text, id
           LIMIT $5 OFFSET $6"#,
        tenant_id,
        query.archived,
        query.kind.map(CatalogKind::key),
        query.text(),
        PAGE_SIZE,
        offset(page),
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter().map(CatalogItem::try_from).collect()
}

pub async fn find(tx: &mut TenantTx, id: Uuid) -> Result<Option<CatalogItem>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query_as!(
        Row,
        r#"SELECT id, kind, code, name, description, unit, unit_price, revision,
                  archived_at IS NOT NULL AS "archived!", created_at, updated_at,
                  EXISTS (SELECT 1 FROM budget_items b
                          WHERE b.tenant_id = $1 AND b.catalog_item_id = catalog_items.id)
                    AS "in_use!"
           FROM catalog_items WHERE tenant_id = $1 AND id = $2"#,
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    found.map(CatalogItem::try_from).transpose()
}

/// Prende o item até o fim da transação e o lê já com o que outra pessoa acabou de gravar.
pub async fn lock(tx: &mut TenantTx, id: Uuid) -> Result<Option<CatalogItem>, AppError> {
    let tenant_id = tx.tenant_id();
    let locked = sqlx::query_scalar!(
        "SELECT id FROM catalog_items WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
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

/// Quais destes não existem na empresa. Até o fim da transação, os outros não podem ser excluídos.
pub async fn missing(tx: &mut TenantTx, ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    let tenant_id = tx.tenant_id();
    // Sempre na mesma ordem, para duas transações não prenderem os itens uma da outra.
    let found = sqlx::query_scalar!(
        "SELECT id FROM catalog_items WHERE tenant_id = $1 AND id = ANY ($2)
         ORDER BY id
         FOR KEY SHARE",
        tenant_id,
        ids,
    )
    .fetch_all(tx.conn())
    .await?;
    Ok(ids
        .iter()
        .copied()
        .filter(|id| !found.contains(id))
        .collect())
}

/// Item que já usa este código, arquivado ou não.
pub async fn by_code(tx: &mut TenantTx, code: &str) -> Result<Option<Existing>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query_as!(
        Existing,
        r#"SELECT id, archived_at IS NOT NULL AS "archived!"
           FROM catalog_items WHERE tenant_id = $1 AND lower(code) = lower($2)"#,
        tenant_id,
        code,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(found)
}

pub async fn insert(tx: &mut TenantTx, data: &CatalogItemData) -> Result<Uuid, AppError> {
    let tenant_id = tx.tenant_id();
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO catalog_items
           (id, tenant_id, kind, code, name, description, unit, unit_price, search_text)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        id,
        tenant_id,
        data.kind.key(),
        data.code,
        data.name,
        data.description,
        data.unit,
        data.unit_price.amount(),
        search_text(data),
    )
    .execute(tx.conn())
    .await?;
    Ok(id)
}

pub async fn update(tx: &mut TenantTx, id: Uuid, data: &CatalogItemData) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE catalog_items
         SET kind = $3, code = $4, name = $5, description = $6, unit = $7, unit_price = $8,
             search_text = $9, revision = revision + 1
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        data.kind.key(),
        data.code,
        data.name,
        data.description,
        data.unit,
        data.unit_price.amount(),
        search_text(data),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn set_archived(tx: &mut TenantTx, id: Uuid, archived: bool) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE catalog_items SET archived_at = CASE WHEN $3 THEN now() END
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        archived,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Diz se havia o que excluir.
pub async fn delete(tx: &mut TenantTx, id: Uuid) -> Result<bool, AppError> {
    let tenant_id = tx.tenant_id();
    let done = sqlx::query!(
        "DELETE FROM catalog_items WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(done.rows_affected() > 0)
}
