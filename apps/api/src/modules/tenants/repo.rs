//! Consultas de empresa. Recebem a transação dela, e não uma conexão qualquer.

use super::context::TenantTx;
use crate::shared::error::AppError;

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
