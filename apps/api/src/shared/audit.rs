//! Trilha de auditoria. O banco só aceita inserção nela (gatilho `audit_logs_append_only`).

use std::net::IpAddr;

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{error::AppError, request::RequestContext, secret::Secret};
use crate::app::Settings;

#[derive(Clone, Copy, Debug)]
pub struct AuditEvent {
    pub action: &'static str,
    /// Quem fez. Nulo quando não dá para saber, como numa senha errada.
    pub actor: Option<Uuid>,
    /// Sobre o quê: tipo e identificador.
    pub entity: Option<(&'static str, Uuid)>,
}

/// Grava o evento na mesma transação da mudança que ele descreve.
pub async fn record(
    conn: &mut PgConnection,
    settings: &Settings,
    context: &RequestContext,
    event: AuditEvent,
) -> Result<(), AppError> {
    let ip_hash = hash_ip(&settings.audit_ip_key, context.ip)?;
    sqlx::query!(
        "INSERT INTO audit_logs
           (id, actor_user_id, action, entity_type, entity_id, ip_hash, user_agent, request_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        Uuid::now_v7(),
        event.actor,
        event.action,
        event.entity.map(|(kind, _)| kind),
        event.entity.map(|(_, id)| id),
        ip_hash.as_slice(),
        context.user_agent.as_deref(),
        context.request_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Com chave porque um hash simples de IPv4 se reverte testando todos os endereços.
fn hash_ip(key: &Secret, ip: IpAddr) -> Result<[u8; 32], AppError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key.expose().as_bytes())
        .map_err(|_| AppError::Internal("chave de auditoria inválida"))?;
    mac.update(ip.to_string().as_bytes());
    Ok(mac.finalize().into_bytes().into())
}
