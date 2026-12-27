//! Consultas de clientes e contatos. Filtram pela empresa além do RLS: são duas barreiras
//! (ADR-0008).

use time::OffsetDateTime;
use uuid::Uuid;

use super::dto::{
    Contact, ContactInput, CustomerInput, CustomerKind, CustomerRef, CustomerSummary,
};
use crate::{
    modules::tenants::TenantTx,
    shared::{
        address::Address,
        error::{AppError, Existing},
        pagination::{ListQuery, PAGE_SIZE, offset},
        search,
    },
};

/// Índice que impede dois clientes da empresa com o mesmo documento.
pub const DOCUMENT_INDEX: &str = "customers_document_idx";

/// Chave que impede excluir um cliente com orçamento.
pub const BUDGET_KEY: &str = "budgets_customer_fk";

/// Cliente sem os contatos.
pub struct CustomerRow {
    pub id: Uuid,
    pub data: CustomerInput,
    pub revision: i32,
    pub archived: bool,
    pub in_use: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// Nome, documento, e-mail e os números do telefone.
fn search_text(data: &CustomerInput) -> String {
    let phone = data.phone.as_deref().map(|phone| {
        phone
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>()
    });
    search::text(
        &data.name,
        &[
            data.document.as_deref(),
            data.email.as_deref(),
            phone.as_deref(),
        ],
    )
}

fn address_json(data: &CustomerInput) -> Result<Option<String>, AppError> {
    data.address
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|_| AppError::Internal("endereço que não vira JSON"))
}

/// Todos os clientes da empresa, até os arquivados.
pub async fn total(tx: &mut TenantTx) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let total = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM customers WHERE tenant_id = $1"#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(total)
}

/// Quantos passam pela busca e pelos filtros.
pub async fn count(tx: &mut TenantTx, query: &ListQuery<CustomerKind>) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let count = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM customers
           WHERE tenant_id = $1 AND (archived_at IS NOT NULL) = $2
             AND ($3::text IS NULL OR kind = $3)
             AND ($4::text IS NULL OR strpos(search_text, $4) > 0
                  OR strpos(search_text, $5::text) > 0)"#,
        tenant_id,
        query.archived,
        query.kind.map(CustomerKind::key),
        query.text(),
        query.compact(),
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(count)
}

/// Em ordem alfabética, sem contar acentos nem maiúsculas. O identificador desempata, para ninguém
/// se repetir nem sumir entre uma página e outra.
pub async fn list(
    tx: &mut TenantTx,
    query: &ListQuery<CustomerKind>,
    page: i64,
) -> Result<Vec<CustomerSummary>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"SELECT id, kind, name, document, email::text AS email, phone,
                  archived_at IS NOT NULL AS "archived!"
           FROM customers
           WHERE tenant_id = $1 AND (archived_at IS NOT NULL) = $2
             AND ($3::text IS NULL OR kind = $3)
             AND ($4::text IS NULL OR strpos(search_text, $4) > 0
                  OR strpos(search_text, $5::text) > 0)
           ORDER BY search_text, id
           LIMIT $6 OFFSET $7"#,
        tenant_id,
        query.archived,
        query.kind.map(CustomerKind::key),
        query.text(),
        query.compact(),
        PAGE_SIZE,
        offset(page),
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(CustomerSummary {
                id: row.id,
                kind: CustomerKind::from_stored(&row.kind)?,
                name: row.name,
                document: row.document,
                email: row.email,
                phone: row.phone,
                archived: row.archived,
            })
        })
        .collect()
}

pub async fn find(tx: &mut TenantTx, id: Uuid) -> Result<Option<CustomerRow>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query!(
        r#"SELECT kind, name, document, email::text AS email, phone, address::text AS address,
                  notes, revision, archived_at IS NOT NULL AS "archived!", created_at, updated_at,
                  EXISTS (SELECT 1 FROM budgets b
                          WHERE b.tenant_id = $1 AND b.customer_id = $2) AS "in_use!"
           FROM customers WHERE tenant_id = $1 AND id = $2"#,
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    let Some(row) = found else {
        return Ok(None);
    };
    let address = row
        .address
        .map(|json| serde_json::from_str::<Address>(&json))
        .transpose()
        .map_err(|_| AppError::Internal("endereço ilegível no banco"))?;
    Ok(Some(CustomerRow {
        id,
        data: CustomerInput {
            kind: CustomerKind::from_stored(&row.kind)?,
            name: row.name,
            document: row.document,
            email: row.email,
            phone: row.phone,
            address,
            notes: row.notes,
        },
        revision: row.revision,
        archived: row.archived,
        in_use: row.in_use,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }))
}

/// O que os outros módulos mostram do cliente. Até o fim da transação, ele não pode ser excluído.
pub async fn reference(tx: &mut TenantTx, id: Uuid) -> Result<Option<CustomerRef>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query_as!(
        CustomerRef,
        r#"SELECT id, name, archived_at IS NOT NULL AS "archived!"
           FROM customers WHERE tenant_id = $1 AND id = $2
           FOR KEY SHARE"#,
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(found)
}

/// CPF ou CNPJ de um cliente que existe.
pub async fn tax_document(tx: &mut TenantTx, id: Uuid) -> Result<Option<String>, AppError> {
    let tenant_id = tx.tenant_id();
    let document = sqlx::query_scalar!(
        "SELECT document FROM customers WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(document)
}

/// Prende o cliente até o fim da transação e o lê já com o que outra pessoa acabou de gravar.
pub async fn lock(tx: &mut TenantTx, id: Uuid) -> Result<Option<CustomerRow>, AppError> {
    let tenant_id = tx.tenant_id();
    let locked = sqlx::query_scalar!(
        "SELECT id FROM customers WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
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

/// Cliente que já usa este documento, arquivado ou não.
pub async fn by_document(tx: &mut TenantTx, document: &str) -> Result<Option<Existing>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query_as!(
        Existing,
        r#"SELECT id, archived_at IS NOT NULL AS "archived!"
           FROM customers WHERE tenant_id = $1 AND document = $2"#,
        tenant_id,
        document,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(found)
}

pub async fn insert(tx: &mut TenantTx, data: &CustomerInput) -> Result<Uuid, AppError> {
    let tenant_id = tx.tenant_id();
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO customers
           (id, tenant_id, kind, name, document, email, phone, address, notes, search_text)
         VALUES ($1, $2, $3, $4, $5, $6::text::citext, $7, $8::text::jsonb, $9, $10)",
        id,
        tenant_id,
        data.kind.key(),
        data.name,
        data.document,
        data.email,
        data.phone,
        address_json(data)?,
        data.notes,
        search_text(data),
    )
    .execute(tx.conn())
    .await?;
    Ok(id)
}

pub async fn update(tx: &mut TenantTx, id: Uuid, data: &CustomerInput) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE customers
         SET kind = $3, name = $4, document = $5, email = $6::text::citext, phone = $7,
             address = $8::text::jsonb, notes = $9, search_text = $10, revision = revision + 1
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        data.kind.key(),
        data.name,
        data.document,
        data.email,
        data.phone,
        address_json(data)?,
        data.notes,
        search_text(data),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn set_archived(tx: &mut TenantTx, id: Uuid, archived: bool) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE customers SET archived_at = CASE WHEN $3 THEN now() END
         WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        archived,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Leva os contatos junto. Diz se havia o que excluir.
pub async fn delete(tx: &mut TenantTx, id: Uuid) -> Result<bool, AppError> {
    let tenant_id = tx.tenant_id();
    let done = sqlx::query!(
        "DELETE FROM customers WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(done.rows_affected() > 0)
}

pub async fn contacts(tx: &mut TenantTx, customer_id: Uuid) -> Result<Vec<Contact>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query!(
        r#"SELECT id, name, role, email::text AS email, phone
           FROM customer_contacts WHERE tenant_id = $1 AND customer_id = $2
           ORDER BY created_at, id"#,
        tenant_id,
        customer_id,
    )
    .fetch_all(tx.conn())
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Contact {
            id: row.id,
            data: ContactInput {
                name: row.name,
                role: row.role,
                email: row.email,
                phone: row.phone,
            },
        })
        .collect())
}

pub async fn insert_contact(
    tx: &mut TenantTx,
    customer_id: Uuid,
    data: &ContactInput,
) -> Result<Uuid, AppError> {
    let tenant_id = tx.tenant_id();
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO customer_contacts (id, tenant_id, customer_id, name, role, email, phone)
         VALUES ($1, $2, $3, $4, $5, $6::text::citext, $7)",
        id,
        tenant_id,
        customer_id,
        data.name,
        data.role,
        data.email,
        data.phone,
    )
    .execute(tx.conn())
    .await?;
    Ok(id)
}

pub async fn update_contact(
    tx: &mut TenantTx,
    customer_id: Uuid,
    id: Uuid,
    data: &ContactInput,
) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE customer_contacts SET name = $4, role = $5, email = $6::text::citext, phone = $7
         WHERE tenant_id = $1 AND customer_id = $2 AND id = $3",
        tenant_id,
        customer_id,
        id,
        data.name,
        data.role,
        data.email,
        data.phone,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Diz se havia o que remover.
pub async fn delete_contact(
    tx: &mut TenantTx,
    customer_id: Uuid,
    id: Uuid,
) -> Result<bool, AppError> {
    let tenant_id = tx.tenant_id();
    let done = sqlx::query!(
        "DELETE FROM customer_contacts WHERE tenant_id = $1 AND customer_id = $2 AND id = $3",
        tenant_id,
        customer_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(done.rows_affected() > 0)
}
