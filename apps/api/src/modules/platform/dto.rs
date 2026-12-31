use axum::{
    extract::{FromRequestParts, Query},
    http::request::Parts,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use validator::Validate;

use crate::{
    modules::{
        billing::{NextPlan, Plan, Usage},
        tenants::SuspensionReason,
    },
    shared::{
        audit::PlatformAction,
        error::{AppError, FieldError},
        pagination::{MAX_QUERY_CHARS, PageQuery},
        search::Needle,
        secret::Secret,
        validation,
    },
};

/// Quem administra e se a senha já foi conferida.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminSession {
    pub name: String,
    pub email: String,
    /// Falso: falta digitar a senha.
    pub open: bool,
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminPasswordRequest {
    #[validate(custom(function = "validation::required_password"))]
    pub password: Secret,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TenantState {
    Active,
    Suspended,
}

/// Busca, plano, situação e página da lista de empresas.
#[derive(Debug)]
pub struct TenantsQuery {
    pub needle: Option<Needle>,
    pub plan: Option<String>,
    pub state: Option<TenantState>,
    pub page: PageQuery,
}

#[derive(Deserialize)]
struct Filters {
    q: Option<String>,
    plan: Option<String>,
    state: Option<TenantState>,
}

impl<S: Send + Sync> FromRequestParts<S> for TenantsQuery {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let page = PageQuery::from_request_parts(parts, state).await?;
        let Query(filters) = Query::<Filters>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Validation(Vec::new()))?;
        let typed = filters.q.unwrap_or_default();
        if typed.chars().count() > MAX_QUERY_CHARS {
            return Err(AppError::Validation(vec![FieldError::new(
                "q",
                "too_long",
                "Use no máximo 120 caracteres.",
            )]));
        }
        Ok(Self {
            needle: Needle::parse(&typed),
            plan: filters.plan,
            state: filters.state,
            page,
        })
    }
}

/// Tudo o que a administração vê de uma empresa. Clientes, valores, propostas e documentos dela não
/// estão aqui, e a conexão usada nem os alcança.
#[derive(Debug, Serialize, ToSchema)]
pub struct PlatformTenant {
    pub slug: String,
    pub name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// O que vale hoje.
    pub plan: Plan,
    /// Troca que o Dono marcou. Vazio se não há.
    #[schema(required, nullable)]
    pub next_plan: Option<NextPlan>,
    pub usage: Usage,
    /// Vazio se não está suspensa.
    #[schema(required, nullable)]
    pub suspension: Option<PlatformSuspension>,
    pub owners: Vec<PlatformOwner>,
}

/// Desde quando, e por quê. A empresa não vê o motivo quando é um pedido judicial.
#[derive(Debug, Serialize, ToSchema)]
pub struct PlatformSuspension {
    #[serde(with = "time::serde::rfc3339")]
    pub since: OffsetDateTime,
    pub reason: SuspensionReason,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlatformOwner {
    pub name: String,
    pub email: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SuspensionRequest {
    #[schema(value_type = SuspensionReason)]
    pub reason: String,
}

/// Uma ação da administração.
#[derive(Debug, Serialize, ToSchema)]
pub struct PlatformAuditEntry {
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// Quem fez. Vazio no comando do servidor, que não sabe quem o digitou.
    #[schema(required, nullable)]
    pub by: Option<String>,
    /// Vazio se foi gravada por uma versão mais nova da API.
    #[schema(required, nullable)]
    pub action: Option<PlatformAction>,
    /// De quem é o acesso dado, tirado ou usado.
    #[schema(required, nullable)]
    pub person: Option<String>,
    #[schema(required, nullable)]
    pub tenant: Option<PlatformAuditTenant>,
    /// Os nomes dos dois planos.
    #[schema(required, nullable)]
    pub plan_change: Option<PlanChange>,
    /// O motivo da suspensão, ou o novo.
    #[schema(required, nullable)]
    pub reason: Option<SuspensionReason>,
    /// O motivo anterior, quando só ele mudou.
    #[schema(required, nullable)]
    pub previous_reason: Option<SuspensionReason>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlatformAuditTenant {
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanChange {
    pub from: String,
    pub to: String,
}
