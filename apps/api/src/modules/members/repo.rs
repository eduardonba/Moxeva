//! Consultas de membros. Filtram pela empresa além do RLS: são duas barreiras (ADR-0008).

use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    modules::tenants::{Role, TenantTx},
    shared::{
        error::AppError,
        pagination::{PAGE_SIZE, offset},
    },
};

pub struct MemberRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub joined_at: OffsetDateTime,
}

/// Linha como vem do banco, com a função ainda em texto.
struct Row {
    id: Uuid,
    user_id: Uuid,
    name: String,
    email: String,
    role_key: String,
    joined_at: OffsetDateTime,
}

impl TryFrom<Row> for MemberRow {
    type Error = AppError;

    fn try_from(row: Row) -> Result<Self, Self::Error> {
        Ok(Self {
            role: Role::from_catalog(&row.role_key)?,
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            email: row.email,
            joined_at: row.joined_at,
        })
    }
}

pub async fn count(tx: &mut TenantTx) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let total = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM tenant_memberships WHERE tenant_id = $1"#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(total)
}

/// Em ordem alfabética do português. O identificador desempata, para ninguém se repetir nem sumir
/// entre uma página e outra.
pub async fn list(tx: &mut TenantTx, page: i64) -> Result<Vec<MemberRow>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT m.id, m.user_id, u.name, u.email::text AS "email!", m.role_key,
                  m.created_at AS joined_at
           FROM tenant_memberships m JOIN users u ON u.id = m.user_id
           WHERE m.tenant_id = $1
           ORDER BY u.name COLLATE "pt-BR-x-icu", m.id
           LIMIT $2 OFFSET $3"#,
        tenant_id,
        PAGE_SIZE,
        offset(page),
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter().map(MemberRow::try_from).collect()
}
