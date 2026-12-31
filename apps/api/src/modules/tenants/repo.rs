//! Consultas de empresa. Recebem a transação dela, e não uma conexão qualquer.

use uuid::Uuid;

use super::{
    context::{TenantTx, UserTx},
    dto::TenantSummary,
    role::Role,
};
use crate::shared::error::AppError;

/// Empresas da pessoa em ordem alfabética. Mostra no máximo 100. A ordem do português vai escrita na
/// consulta porque a padrão muda com o servidor: na imagem do Docker, "Ótica" viria depois de "Zeta".
pub async fn list(tx: &mut UserTx) -> Result<Vec<TenantSummary>, AppError> {
    let user_id = tx.user_id();
    let rows = sqlx::query!(
        r#"SELECT t.slug, t.name, m.role_key, b.tenant_id IS NOT NULL AS "suspended!"
           FROM tenant_memberships m JOIN tenants t ON t.id = m.tenant_id
           LEFT JOIN tenant_blocks b ON b.tenant_id = t.id AND b.kind = 'suspended'
           WHERE m.user_id = $1
           ORDER BY t.name COLLATE "pt-BR-x-icu", t.slug
           LIMIT 100"#,
        user_id,
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(TenantSummary {
                role: Role::from_catalog(&row.role_key)?,
                slug: row.slug,
                name: row.name,
                suspended: row.suspended,
            })
        })
        .collect()
}

/// Endereço da última empresa aberta. Vazio se a pessoa saiu dela.
pub async fn last_opened(tx: &mut UserTx) -> Result<Option<String>, AppError> {
    let user_id = tx.user_id();
    let slug = sqlx::query_scalar!(
        "SELECT t.slug
         FROM users u
         JOIN tenant_memberships m ON m.tenant_id = u.last_tenant_id AND m.user_id = u.id
         JOIN tenants t ON t.id = m.tenant_id
         WHERE u.id = $1",
        user_id,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(slug)
}

/// Quantas empresas a pessoa tem como Dono. Prende a linha dela até o fim da transação, para que
/// duas criações ao mesmo tempo contem uma de cada vez. Com `NO KEY`, ela ainda consegue entrar
/// em outro dispositivo enquanto isso.
pub async fn count_owned(tx: &mut UserTx) -> Result<i64, AppError> {
    let user_id = tx.user_id();
    sqlx::query!(
        "SELECT id FROM users WHERE id = $1 FOR NO KEY UPDATE",
        user_id,
    )
    .fetch_one(tx.conn())
    .await?;
    let owned = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM tenant_memberships
           WHERE user_id = $1 AND role_key = 'owner'"#,
        user_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(owned)
}

/// `false` se outra empresa já usa o endereço.
pub async fn insert(tx: &mut TenantTx, slug: &str, name: &str) -> Result<bool, AppError> {
    let tenant_id = tx.tenant_id();
    let inserted = sqlx::query!(
        "INSERT INTO tenants (id, slug, name) VALUES ($1, $2, $3)
         ON CONFLICT (slug) DO NOTHING",
        tenant_id,
        slug,
        name,
    )
    .execute(tx.conn())
    .await?;
    Ok(inserted.rows_affected() == 1)
}

/// Liga a pessoa da transação à empresa dela.
pub async fn insert_membership(tx: &mut TenantTx, role: Role) -> Result<(), AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    sqlx::query!(
        "INSERT INTO tenant_memberships (id, tenant_id, user_id, role_key)
         VALUES ($1, $2, $3, $4)",
        Uuid::now_v7(),
        tenant_id,
        user_id,
        role.key(),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Renomeia e devolve o nome anterior. Vazio se o nome já era esse.
pub async fn rename(tx: &mut TenantTx, name: &str) -> Result<Option<String>, AppError> {
    let tenant_id = tx.tenant_id();
    let previous = sqlx::query_scalar!(
        r#"UPDATE tenants SET name = $2 WHERE id = $1 AND name <> $2
           RETURNING old.name AS "previous!""#,
        tenant_id,
        name,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(previous)
}

/// Guarda a empresa como a última aberta pela pessoa. Não grava nada se já era.
pub async fn remember(tx: &mut TenantTx) -> Result<(), AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    sqlx::query!(
        "UPDATE users SET last_tenant_id = $2
         WHERE id = $1 AND last_tenant_id IS DISTINCT FROM $2",
        user_id,
        tenant_id,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}
