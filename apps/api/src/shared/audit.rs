//! Trilha de auditoria. O banco só aceita inserção nela (gatilho `audit_logs_append_only`).

mod action;

use std::net::IpAddr;

use hmac::{Hmac, KeyInit, Mac};
use serde_json::Value;
use sha2::Sha256;
use sqlx::PgConnection;
use uuid::Uuid;

pub use action::{AccountAction, AuditAction, PlatformAction, Subject, TenantAction};

use super::{error::AppError, request::RequestContext, secret::Secret};
use crate::app::Settings;

#[derive(Clone, Debug)]
pub struct AuditEvent {
    pub action: AuditAction,
    /// Quem fez. Nulo quando não dá para saber, como numa senha errada.
    pub actor: Option<Uuid>,
    /// Sobre o quê: tipo e identificador.
    pub entity: Option<(&'static str, Uuid)>,
    /// O que mudou, sem segredos: `{"campo": {"from": …, "to": …}}`.
    pub changes: Option<Value>,
}

/// Nomes dos campos que mudaram, sem os valores: a auditoria não guarda dados de clientes.
pub fn changed_fields(
    compared: impl IntoIterator<Item = (&'static str, bool)>,
) -> Vec<&'static str> {
    compared
        .into_iter()
        .filter_map(|(field, changed)| changed.then_some(field))
        .collect()
}

/// Grava o evento na mesma transação da mudança que ele descreve. A empresa vem do contexto
/// aberto nela, e não de um parâmetro que alguém possa trocar.
pub async fn record(
    conn: &mut PgConnection,
    settings: &Settings,
    context: &RequestContext,
    event: AuditEvent,
) -> Result<(), AppError> {
    let ip_hash = hash_ip(&settings.audit_ip_key, context.ip)?;
    sqlx::query!(
        "INSERT INTO audit_logs
           (id, tenant_id, actor_user_id, action, entity_type, entity_id, changes, ip_hash,
            user_agent, request_id)
         VALUES ($1, app_current_tenant(), $2, $3, $4, $5, $6::text::jsonb, $7, $8, $9)",
        Uuid::now_v7(),
        event.actor,
        event.action.key(),
        event.entity.map(|(kind, _)| kind),
        event.entity.map(|(_, id)| id),
        event.changes.map(|changes| changes.to_string()),
        ip_hash.as_slice(),
        context.user_agent.as_deref(),
        context.request_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// O que a administração do Moxeva fez.
#[derive(Clone, Debug)]
pub struct PlatformEvent {
    pub action: PlatformAction,
    /// Vazio só no comando do servidor, que não sabe quem o digitou.
    pub actor: Option<Uuid>,
    pub entity: Option<(&'static str, Uuid)>,
    pub changes: Option<Value>,
}

/// Grava na trilha da administração, na mesma transação da mudança. Só com a role `app_admin`.
/// `request` é vazio no comando do servidor.
pub async fn record_platform(
    conn: &mut PgConnection,
    request: Option<(&Settings, &RequestContext)>,
    event: PlatformEvent,
) -> Result<(), AppError> {
    let ip_hash = request
        .map(|(settings, context)| hash_ip(&settings.audit_ip_key, context.ip))
        .transpose()?;
    let context = request.map(|(_, context)| context);
    sqlx::query!(
        "INSERT INTO audit_logs
           (id, actor_user_id, action, entity_type, entity_id, changes, ip_hash, user_agent,
            request_id)
         VALUES ($1, $2, $3, $4, $5, $6::text::jsonb, $7, $8, $9)",
        Uuid::now_v7(),
        event.actor,
        event.action.key(),
        event.entity.map(|(kind, _)| kind),
        event.entity.map(|(_, id)| id),
        event.changes.map(|changes| changes.to_string()),
        ip_hash.as_ref().map(<[u8; 32]>::as_slice),
        context.and_then(|context| context.user_agent.as_deref()),
        context.and_then(|context| context.request_id),
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// A linha que a empresa vê de uma ação da administração. Não recebe quem fez nem de onde: o que
/// não chega aqui não vaza por aqui.
pub async fn record_for_tenant(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    action: PlatformAction,
    changes: Option<Value>,
) -> Result<(), AppError> {
    sqlx::query!(
        "INSERT INTO audit_logs (id, tenant_id, action, entity_type, entity_id, changes)
         VALUES ($1, $2, $3, 'tenant', $2, $4::text::jsonb)",
        Uuid::now_v7(),
        tenant_id,
        action.key(),
        changes.map(|changes| changes.to_string()),
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Com chave porque um hash simples de IPv4 se reverte testando todos os endereços.
pub(crate) fn hash_ip(key: &Secret, ip: IpAddr) -> Result<[u8; 32], AppError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key.expose().as_bytes())
        .map_err(|_| AppError::Internal("chave de auditoria inválida"))?;
    mac.update(ip.to_string().as_bytes());
    Ok(mac.finalize().into_bytes().into())
}
