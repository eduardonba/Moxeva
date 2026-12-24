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

/// Vínculo com este identificador nesta empresa.
pub async fn find(tx: &mut TenantTx, id: Uuid) -> Result<Option<MemberRow>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query_as!(
        Row,
        r#"SELECT m.id, m.user_id, u.name, u.email::text AS "email!", m.role_key,
                  m.created_at AS joined_at
           FROM tenant_memberships m JOIN users u ON u.id = m.user_id
           WHERE m.tenant_id = $1 AND m.id = $2"#,
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    found.map(MemberRow::try_from).transpose()
}

/// Vínculo de quem está na transação.
pub async fn find_own(tx: &mut TenantTx) -> Result<Option<MemberRow>, AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    let id = sqlx::query_scalar!(
        "SELECT id FROM tenant_memberships WHERE tenant_id = $1 AND user_id = $2",
        tenant_id,
        user_id,
    )
    .fetch_optional(tx.conn())
    .await?;
    match id {
        Some(id) => find(tx, id).await,
        None => Ok(None),
    }
}

/// É Dono e não há outro.
pub async fn is_last_owner(tx: &mut TenantTx, member: &MemberRow) -> Result<bool, AppError> {
    if member.role != Role::Owner {
        return Ok(false);
    }
    let tenant_id = tx.tenant_id();
    let last = sqlx::query_scalar!(
        r#"SELECT NOT EXISTS (
             SELECT 1 FROM tenant_memberships
             WHERE tenant_id = $1 AND role_key = 'owner' AND id <> $2) AS "last!""#,
        tenant_id,
        member.id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(last)
}

/// A função nova não tem alguma permissão da antiga.
pub async fn narrows(tx: &mut TenantTx, from: Role, to: Role) -> Result<bool, AppError> {
    let narrows = sqlx::query_scalar!(
        r#"SELECT EXISTS (
             SELECT permission_key FROM role_permissions WHERE role_key = $1
             EXCEPT
             SELECT permission_key FROM role_permissions WHERE role_key = $2) AS "narrows!""#,
        from.key(),
        to.key(),
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(narrows)
}

pub async fn set_role(tx: &mut TenantTx, id: Uuid, role: Role) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE tenant_memberships SET role_key = $3 WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
        role.key(),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

pub async fn delete(tx: &mut TenantTx, id: Uuid) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "DELETE FROM tenant_memberships WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Cancela os convites que a pessoa enviou e ninguém aceitou. Sem isso, um Administrador prestes a
/// ser removido deixaria uma porta aberta.
pub async fn revoke_invitations_of(tx: &mut TenantTx, user_id: Uuid) -> Result<u64, AppError> {
    let tenant_id = tx.tenant_id();
    let revoked = sqlx::query!(
        "UPDATE tenant_invitations SET revoked_at = now()
         WHERE tenant_id = $1 AND invited_by = $2 AND accepted_at IS NULL AND revoked_at IS NULL",
        tenant_id,
        user_id,
    )
    .execute(tx.conn())
    .await?;
    Ok(revoked.rows_affected())
}
