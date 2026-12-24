use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::{
    modules::tenants::TenantSummary,
    shared::{secret::Secret, validation},
};

/// Pessoa da sessão atual.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct Me {
    pub id: Uuid,
    pub name: String,
    pub email: String,
}

/// Pessoa da sessão atual e as empresas de que ela participa.
#[derive(Debug, Serialize, ToSchema)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    /// Em ordem alfabética, no máximo 100.
    pub tenants: Vec<TenantSummary>,
    /// Endereço da última empresa aberta. Nulo se nenhuma foi, ou se a pessoa saiu dela.
    #[schema(required = true)]
    pub last_tenant: Option<String>,
}

/// O e-mail não pode ser trocado por aqui: isso exigiria confirmar o endereço novo.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateMeRequest {
    #[serde(deserialize_with = "validation::trimmed")]
    #[validate(custom(function = "validation::person_name"))]
    pub name: String,
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangePasswordRequest {
    #[validate(custom(function = "validation::required_password"))]
    pub current_password: Secret,
    #[validate(custom(function = "validation::required_password"))]
    pub new_password: Secret,
}

/// Dispositivo conectado à conta.
#[derive(Debug, Serialize, ToSchema)]
pub struct SessionInfo {
    pub id: Uuid,
    pub ip: String,
    pub user_agent: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Precisão de 5 minutos.
    #[serde(with = "time::serde::rfc3339")]
    pub last_seen_at: OffsetDateTime,
    /// É o dispositivo que fez esta requisição.
    pub current: bool,
}
